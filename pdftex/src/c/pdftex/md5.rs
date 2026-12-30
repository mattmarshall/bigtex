//! From `md5`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn md5_process(&mut self, pms: Ptr<Md5StateS>, data: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let xbuf = self.external.c.memory.local::<u32>(16);
        let mut a: u32 = self.external.c.memory.get(pms.abcd());
        let mut b: u32 = self.external.c.memory.get(pms.abcd().at(1));
        let mut c: u32 = self.external.c.memory.get(pms.abcd().at(2));
        let mut d: u32 = self.external.c.memory.get(pms.abcd().at(3));
        let mut t: u32 = 0;
        let mut X_: Ptr<u32> = Ptr::null();
        {
            if self.external.c.memory.get(self.external.c.md5_process_w.cast::<u8>()) != 0 {
                if data.address() as i64 & 3 == 0 {
                    X_ = data.cast::<u32>();
                } else {
                    self.external.c.memory.memcpy(xbuf.cast::<Void>(), data.cast::<Void>(), 64);
                    X_ = xbuf;
                }
            } else {
                let mut xp: Ptr<u8> = data;
                let mut i: i32 = 0;
                X_ = xbuf;
                i = 0;
                while i < 16 {
                    self.external.c.memory.set(xbuf.at(i), (self.external.c.memory.get(xp) as i32 + ((self.external.c.memory.get(xp.at(1)) as i32) << 8) + ((self.external.c.memory.get(xp.at(2)) as i32) << 16) + ((self.external.c.memory.get(xp.at(3)) as i32) << 24)) as u32);
                    i += 1;
                    xp = xp.at(4);
                }
            }
        }
        t = a.wrapping_add(b & c | !b & d).wrapping_add(self.external.c.memory.get(X_)).wrapping_add(3614090360);
        a = (t << 7 | t >> 25).wrapping_add(b);
        t = d.wrapping_add(a & b | !a & c).wrapping_add(self.external.c.memory.get(X_.at(1))).wrapping_add(3905402710);
        d = (t << 12 | t >> 20).wrapping_add(a);
        t = c.wrapping_add(d & a | !d & b).wrapping_add(self.external.c.memory.get(X_.at(2))).wrapping_add(606105819);
        c = (t << 17 | t >> 15).wrapping_add(d);
        t = b.wrapping_add(c & d | !c & a).wrapping_add(self.external.c.memory.get(X_.at(3))).wrapping_add(3250441966);
        b = (t << 22 | t >> 10).wrapping_add(c);
        t = a.wrapping_add(b & c | !b & d).wrapping_add(self.external.c.memory.get(X_.at(4))).wrapping_add(4118548399);
        a = (t << 7 | t >> 25).wrapping_add(b);
        t = d.wrapping_add(a & b | !a & c).wrapping_add(self.external.c.memory.get(X_.at(5))).wrapping_add(1200080426);
        d = (t << 12 | t >> 20).wrapping_add(a);
        t = c.wrapping_add(d & a | !d & b).wrapping_add(self.external.c.memory.get(X_.at(6))).wrapping_add(2821735955);
        c = (t << 17 | t >> 15).wrapping_add(d);
        t = b.wrapping_add(c & d | !c & a).wrapping_add(self.external.c.memory.get(X_.at(7))).wrapping_add(4249261313);
        b = (t << 22 | t >> 10).wrapping_add(c);
        t = a.wrapping_add(b & c | !b & d).wrapping_add(self.external.c.memory.get(X_.at(8))).wrapping_add(1770035416);
        a = (t << 7 | t >> 25).wrapping_add(b);
        t = d.wrapping_add(a & b | !a & c).wrapping_add(self.external.c.memory.get(X_.at(9))).wrapping_add(2336552879);
        d = (t << 12 | t >> 20).wrapping_add(a);
        t = c.wrapping_add(d & a | !d & b).wrapping_add(self.external.c.memory.get(X_.at(10))).wrapping_add(4294925233);
        c = (t << 17 | t >> 15).wrapping_add(d);
        t = b.wrapping_add(c & d | !c & a).wrapping_add(self.external.c.memory.get(X_.at(11))).wrapping_add(2304563134);
        b = (t << 22 | t >> 10).wrapping_add(c);
        t = a.wrapping_add(b & c | !b & d).wrapping_add(self.external.c.memory.get(X_.at(12))).wrapping_add(1804603682);
        a = (t << 7 | t >> 25).wrapping_add(b);
        t = d.wrapping_add(a & b | !a & c).wrapping_add(self.external.c.memory.get(X_.at(13))).wrapping_add(4254626195);
        d = (t << 12 | t >> 20).wrapping_add(a);
        t = c.wrapping_add(d & a | !d & b).wrapping_add(self.external.c.memory.get(X_.at(14))).wrapping_add(2792965006);
        c = (t << 17 | t >> 15).wrapping_add(d);
        t = b.wrapping_add(c & d | !c & a).wrapping_add(self.external.c.memory.get(X_.at(15))).wrapping_add(1236535329);
        b = (t << 22 | t >> 10).wrapping_add(c);
        t = a.wrapping_add(b & d | c & !d).wrapping_add(self.external.c.memory.get(X_.at(1))).wrapping_add(4129170786);
        a = (t << 5 | t >> 27).wrapping_add(b);
        t = d.wrapping_add(a & c | b & !c).wrapping_add(self.external.c.memory.get(X_.at(6))).wrapping_add(3225465664);
        d = (t << 9 | t >> 23).wrapping_add(a);
        t = c.wrapping_add(d & b | a & !b).wrapping_add(self.external.c.memory.get(X_.at(11))).wrapping_add(643717713);
        c = (t << 14 | t >> 18).wrapping_add(d);
        t = b.wrapping_add(c & a | d & !a).wrapping_add(self.external.c.memory.get(X_)).wrapping_add(3921069994);
        b = (t << 20 | t >> 12).wrapping_add(c);
        t = a.wrapping_add(b & d | c & !d).wrapping_add(self.external.c.memory.get(X_.at(5))).wrapping_add(3593408605);
        a = (t << 5 | t >> 27).wrapping_add(b);
        t = d.wrapping_add(a & c | b & !c).wrapping_add(self.external.c.memory.get(X_.at(10))).wrapping_add(38016083);
        d = (t << 9 | t >> 23).wrapping_add(a);
        t = c.wrapping_add(d & b | a & !b).wrapping_add(self.external.c.memory.get(X_.at(15))).wrapping_add(3634488961);
        c = (t << 14 | t >> 18).wrapping_add(d);
        t = b.wrapping_add(c & a | d & !a).wrapping_add(self.external.c.memory.get(X_.at(4))).wrapping_add(3889429448);
        b = (t << 20 | t >> 12).wrapping_add(c);
        t = a.wrapping_add(b & d | c & !d).wrapping_add(self.external.c.memory.get(X_.at(9))).wrapping_add(568446438);
        a = (t << 5 | t >> 27).wrapping_add(b);
        t = d.wrapping_add(a & c | b & !c).wrapping_add(self.external.c.memory.get(X_.at(14))).wrapping_add(3275163606);
        d = (t << 9 | t >> 23).wrapping_add(a);
        t = c.wrapping_add(d & b | a & !b).wrapping_add(self.external.c.memory.get(X_.at(3))).wrapping_add(4107603335);
        c = (t << 14 | t >> 18).wrapping_add(d);
        t = b.wrapping_add(c & a | d & !a).wrapping_add(self.external.c.memory.get(X_.at(8))).wrapping_add(1163531501);
        b = (t << 20 | t >> 12).wrapping_add(c);
        t = a.wrapping_add(b & d | c & !d).wrapping_add(self.external.c.memory.get(X_.at(13))).wrapping_add(2850285829);
        a = (t << 5 | t >> 27).wrapping_add(b);
        t = d.wrapping_add(a & c | b & !c).wrapping_add(self.external.c.memory.get(X_.at(2))).wrapping_add(4243563512);
        d = (t << 9 | t >> 23).wrapping_add(a);
        t = c.wrapping_add(d & b | a & !b).wrapping_add(self.external.c.memory.get(X_.at(7))).wrapping_add(1735328473);
        c = (t << 14 | t >> 18).wrapping_add(d);
        t = b.wrapping_add(c & a | d & !a).wrapping_add(self.external.c.memory.get(X_.at(12))).wrapping_add(2368359562);
        b = (t << 20 | t >> 12).wrapping_add(c);
        t = a.wrapping_add(b ^ c ^ d).wrapping_add(self.external.c.memory.get(X_.at(5))).wrapping_add(4294588738);
        a = (t << 4 | t >> 28).wrapping_add(b);
        t = d.wrapping_add(a ^ b ^ c).wrapping_add(self.external.c.memory.get(X_.at(8))).wrapping_add(2272392833);
        d = (t << 11 | t >> 21).wrapping_add(a);
        t = c.wrapping_add(d ^ a ^ b).wrapping_add(self.external.c.memory.get(X_.at(11))).wrapping_add(1839030562);
        c = (t << 16 | t >> 16).wrapping_add(d);
        t = b.wrapping_add(c ^ d ^ a).wrapping_add(self.external.c.memory.get(X_.at(14))).wrapping_add(4259657740);
        b = (t << 23 | t >> 9).wrapping_add(c);
        t = a.wrapping_add(b ^ c ^ d).wrapping_add(self.external.c.memory.get(X_.at(1))).wrapping_add(2763975236);
        a = (t << 4 | t >> 28).wrapping_add(b);
        t = d.wrapping_add(a ^ b ^ c).wrapping_add(self.external.c.memory.get(X_.at(4))).wrapping_add(1272893353);
        d = (t << 11 | t >> 21).wrapping_add(a);
        t = c.wrapping_add(d ^ a ^ b).wrapping_add(self.external.c.memory.get(X_.at(7))).wrapping_add(4139469664);
        c = (t << 16 | t >> 16).wrapping_add(d);
        t = b.wrapping_add(c ^ d ^ a).wrapping_add(self.external.c.memory.get(X_.at(10))).wrapping_add(3200236656);
        b = (t << 23 | t >> 9).wrapping_add(c);
        t = a.wrapping_add(b ^ c ^ d).wrapping_add(self.external.c.memory.get(X_.at(13))).wrapping_add(681279174);
        a = (t << 4 | t >> 28).wrapping_add(b);
        t = d.wrapping_add(a ^ b ^ c).wrapping_add(self.external.c.memory.get(X_)).wrapping_add(3936430074);
        d = (t << 11 | t >> 21).wrapping_add(a);
        t = c.wrapping_add(d ^ a ^ b).wrapping_add(self.external.c.memory.get(X_.at(3))).wrapping_add(3572445317);
        c = (t << 16 | t >> 16).wrapping_add(d);
        t = b.wrapping_add(c ^ d ^ a).wrapping_add(self.external.c.memory.get(X_.at(6))).wrapping_add(76029189);
        b = (t << 23 | t >> 9).wrapping_add(c);
        t = a.wrapping_add(b ^ c ^ d).wrapping_add(self.external.c.memory.get(X_.at(9))).wrapping_add(3654602809);
        a = (t << 4 | t >> 28).wrapping_add(b);
        t = d.wrapping_add(a ^ b ^ c).wrapping_add(self.external.c.memory.get(X_.at(12))).wrapping_add(3873151461);
        d = (t << 11 | t >> 21).wrapping_add(a);
        t = c.wrapping_add(d ^ a ^ b).wrapping_add(self.external.c.memory.get(X_.at(15))).wrapping_add(530742520);
        c = (t << 16 | t >> 16).wrapping_add(d);
        t = b.wrapping_add(c ^ d ^ a).wrapping_add(self.external.c.memory.get(X_.at(2))).wrapping_add(3299628645);
        b = (t << 23 | t >> 9).wrapping_add(c);
        t = a.wrapping_add(c ^ (b | !d)).wrapping_add(self.external.c.memory.get(X_)).wrapping_add(4096336452);
        a = (t << 6 | t >> 26).wrapping_add(b);
        t = d.wrapping_add(b ^ (a | !c)).wrapping_add(self.external.c.memory.get(X_.at(7))).wrapping_add(1126891415);
        d = (t << 10 | t >> 22).wrapping_add(a);
        t = c.wrapping_add(a ^ (d | !b)).wrapping_add(self.external.c.memory.get(X_.at(14))).wrapping_add(2878612391);
        c = (t << 15 | t >> 17).wrapping_add(d);
        t = b.wrapping_add(d ^ (c | !a)).wrapping_add(self.external.c.memory.get(X_.at(5))).wrapping_add(4237533241);
        b = (t << 21 | t >> 11).wrapping_add(c);
        t = a.wrapping_add(c ^ (b | !d)).wrapping_add(self.external.c.memory.get(X_.at(12))).wrapping_add(1700485571);
        a = (t << 6 | t >> 26).wrapping_add(b);
        t = d.wrapping_add(b ^ (a | !c)).wrapping_add(self.external.c.memory.get(X_.at(3))).wrapping_add(2399980690);
        d = (t << 10 | t >> 22).wrapping_add(a);
        t = c.wrapping_add(a ^ (d | !b)).wrapping_add(self.external.c.memory.get(X_.at(10))).wrapping_add(4293915773);
        c = (t << 15 | t >> 17).wrapping_add(d);
        t = b.wrapping_add(d ^ (c | !a)).wrapping_add(self.external.c.memory.get(X_.at(1))).wrapping_add(2240044497);
        b = (t << 21 | t >> 11).wrapping_add(c);
        t = a.wrapping_add(c ^ (b | !d)).wrapping_add(self.external.c.memory.get(X_.at(8))).wrapping_add(1873313359);
        a = (t << 6 | t >> 26).wrapping_add(b);
        t = d.wrapping_add(b ^ (a | !c)).wrapping_add(self.external.c.memory.get(X_.at(15))).wrapping_add(4264355552);
        d = (t << 10 | t >> 22).wrapping_add(a);
        t = c.wrapping_add(a ^ (d | !b)).wrapping_add(self.external.c.memory.get(X_.at(6))).wrapping_add(2734768916);
        c = (t << 15 | t >> 17).wrapping_add(d);
        t = b.wrapping_add(d ^ (c | !a)).wrapping_add(self.external.c.memory.get(X_.at(13))).wrapping_add(1309151649);
        b = (t << 21 | t >> 11).wrapping_add(c);
        t = a.wrapping_add(c ^ (b | !d)).wrapping_add(self.external.c.memory.get(X_.at(4))).wrapping_add(4149444226);
        a = (t << 6 | t >> 26).wrapping_add(b);
        t = d.wrapping_add(b ^ (a | !c)).wrapping_add(self.external.c.memory.get(X_.at(11))).wrapping_add(3174756917);
        d = (t << 10 | t >> 22).wrapping_add(a);
        t = c.wrapping_add(a ^ (d | !b)).wrapping_add(self.external.c.memory.get(X_.at(2))).wrapping_add(718787259);
        c = (t << 15 | t >> 17).wrapping_add(d);
        t = b.wrapping_add(d ^ (c | !a)).wrapping_add(self.external.c.memory.get(X_.at(9))).wrapping_add(3951481745);
        b = (t << 21 | t >> 11).wrapping_add(c);
        self.external.c.memory.set(pms.abcd(), self.external.c.memory.get(pms.abcd()).wrapping_add(a));
        let place = pms.abcd().at(1);
        self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(b));
        let place_2 = pms.abcd().at(2);
        self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(c));
        let place_3 = pms.abcd().at(3);
        self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(d));
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn md5_init(&mut self, pms: Ptr<Md5StateS>) {
        self.external.c.memory.set(pms.count().at(1), 0);
        self.external.c.memory.set(pms.count(), 0);
        self.external.c.memory.set(pms.abcd(), 1732584193);
        self.external.c.memory.set(pms.abcd().at(1), 4023233417);
        self.external.c.memory.set(pms.abcd().at(2), 2562383102);
        self.external.c.memory.set(pms.abcd().at(3), 271733878);
    }

    pub(crate) fn md5_append(&mut self, pms: Ptr<Md5StateS>, data: Ptr<u8>, nbytes: i32) {
        let mut p: Ptr<u8> = data;
        let mut left: i32 = nbytes;
        let offset: i32 = (self.external.c.memory.get(pms.count()) >> 3 & 63) as i32;
        let nbits: u32 = (nbytes << 3) as u32;
        if nbytes <= 0 {
            return;
        }
        let place = pms.count().at(1);
        self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add((nbytes >> 29) as u32));
        self.external.c.memory.set(pms.count(), self.external.c.memory.get(pms.count()).wrapping_add(nbits));
        if self.external.c.memory.get(pms.count()) < nbits {
            let place_2 = pms.count().at(1);
            self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(1));
        }
        if offset != 0 {
            let copy: i32 = if offset + nbytes > 64 { 64 - offset } else { nbytes };
            self.external.c.memory.memcpy(pms.buf().at(offset).cast::<Void>(), p.cast::<Void>(), copy as u64);
            if offset + copy < 64 {
                return;
            }
            p = p.at(copy);
            left -= copy;
            self.md5_process(pms, pms.buf());
        }
        while left >= 64 {
            self.md5_process(pms, p);
            p = p.at(64);
            left -= 64;
        }
        if left != 0 {
            self.external.c.memory.memcpy(pms.buf().cast::<Void>(), p.cast::<Void>(), left as u64);
        }
    }

    pub(crate) fn md5_finish(&mut self, pms: Ptr<Md5StateS>, digest: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let data = self.external.c.memory.local::<u8>(8);
        let mut i: i32 = 0;
        i = 0;
        while i < 8 {
            self.external.c.memory.set(data.at(i), (self.external.c.memory.get(pms.count().at(i >> 2)) >> ((i & 3) << 3)) as u8);
            i += 1;
        }
        self.md5_append(pms, self.external.c.md5_finish_pad, (55_u32.wrapping_sub(self.external.c.memory.get(pms.count()) >> 3) & 63).wrapping_add(1) as i32);
        self.md5_append(pms, data, 8);
        i = 0;
        while i < 16 {
            self.external.c.memory.set(digest.at(i), (self.external.c.memory.get(pms.abcd().at(i >> 2)) >> ((i & 3) << 3)) as u8);
            i += 1;
        }
        self.external.c.memory.leave(frame);
    }
}
