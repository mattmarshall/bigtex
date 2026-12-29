//! From `inflate`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn inflateStateCheck(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut state: Ptr<InflateState> = Ptr::null();
        if strm.is_null() || self.external.c.memory.get(strm.zalloc()).is_null() || self.external.c.memory.get(strm.zfree()).is_null() {
            return 1;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        if state.is_null() || self.external.c.memory.get(state.strm()) != strm || self.external.c.memory.get(state.mode()) < 16180 || self.external.c.memory.get(state.mode()) > 16211 {
            return 1;
        }
        0
    }

    fn inflateResetKeep(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut state: Ptr<InflateState> = Ptr::null();
        if self.inflateStateCheck(strm) != 0 {
            return -2;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        self.external.c.memory.set(state.total(), 0);
        self.external.c.memory.set(strm.total_out(), 0);
        self.external.c.memory.set(strm.total_in(), 0);
        self.external.c.memory.set(strm.msg(), Ptr::null());
        if self.external.c.memory.get(state.wrap()) != 0 {
            self.external.c.memory.set(strm.adler(), (self.external.c.memory.get(state.wrap()) & 1) as u64);
        }
        self.external.c.memory.set(state.mode(), 16180);
        self.external.c.memory.set(state.last(), 0);
        self.external.c.memory.set(state.havedict(), 0);
        self.external.c.memory.set(state.flags(), -1);
        self.external.c.memory.set(state.dmax(), 32768);
        self.external.c.memory.set(state.head(), Ptr::null());
        self.external.c.memory.set(state.hold(), 0);
        self.external.c.memory.set(state.bits(), 0);
        let value = state.codes();
        self.external.c.memory.set(state.next(), value);
        let value_2 = value;
        self.external.c.memory.set(state.distcode(), value_2);
        self.external.c.memory.set(state.lencode(), value_2);
        self.external.c.memory.set(state.sane(), 1);
        self.external.c.memory.set(state.back(), -1);
        0
    }

    pub(crate) fn inflateReset(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut state: Ptr<InflateState> = Ptr::null();
        if self.inflateStateCheck(strm) != 0 {
            return -2;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        self.external.c.memory.set(state.wsize(), 0);
        self.external.c.memory.set(state.whave(), 0);
        self.external.c.memory.set(state.wnext(), 0);
        self.inflateResetKeep(strm)
    }

    pub(crate) fn inflateReset2(&mut self, strm: Ptr<ZStreamS>, mut windowBits: i32) -> i32 {
        let mut wrap: i32 = 0;
        let mut state: Ptr<InflateState> = Ptr::null();
        if self.inflateStateCheck(strm) != 0 {
            return -2;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        if windowBits < 0 {
            if windowBits < -15 {
                return -2;
            }
            wrap = 0;
            windowBits = -windowBits;
        } else {
            wrap = (windowBits >> 4) + 5;
            if windowBits < 48 {
                windowBits &= 15;
            }
        }
        if windowBits != 0 && (windowBits < 8 || windowBits > 15) {
            return -2;
        }
        if !self.external.c.memory.get(state.window()).is_null() && self.external.c.memory.get(state.wbits()) != windowBits as u32 {
            self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(state.window()).cast::<Void>());
            self.external.c.memory.set(state.window(), Ptr::null());
        }
        self.external.c.memory.set(state.wrap(), wrap);
        self.external.c.memory.set(state.wbits(), windowBits as u32);
        self.inflateReset(strm)
    }

    pub(crate) fn inflateInit2_(&mut self, strm: Ptr<ZStreamS>, windowBits: i32, version: Ptr<i8>, stream_size: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut state: Ptr<InflateState> = Ptr::null();
        if version.is_null() || self.external.c.memory.get(version) as i32 != self.external.c.memory.get(c!(b"1.2.13")) as i32 || stream_size != 112 {
            return -6;
        }
        if strm.is_null() {
            return -2;
        }
        self.external.c.memory.set(strm.msg(), Ptr::null());
        if self.external.c.memory.get(strm.zalloc()).is_null() {
            self.external.c.memory.set(strm.zalloc(), ZCALLOC);
            self.external.c.memory.set(strm.opaque(), Ptr::null());
        }
        if self.external.c.memory.get(strm.zfree()).is_null() {
            self.external.c.memory.set(strm.zfree(), ZCFREE);
        }
        state = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), 1, 7160).cast::<InflateState>();
        if state.is_null() {
            return -4;
        }
        self.external.c.memory.set(strm.state(), state.cast::<InternalState>());
        self.external.c.memory.set(state.strm(), strm);
        self.external.c.memory.set(state.window(), Ptr::null());
        self.external.c.memory.set(state.mode(), 16180);
        ret = self.inflateReset2(strm, windowBits);
        if ret != 0 {
            self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), state.cast::<Void>());
            self.external.c.memory.set(strm.state(), Ptr::null());
        }
        ret
    }

    fn fixedtables(&mut self, state: Ptr<InflateState>) {
        self.external.c.memory.set(state.lencode(), self.external.c.fixedtables_lenfix);
        self.external.c.memory.set(state.lenbits(), 9);
        self.external.c.memory.set(state.distcode(), self.external.c.fixedtables_distfix);
        self.external.c.memory.set(state.distbits(), 5);
    }

    fn updatewindow(&mut self, strm: Ptr<ZStreamS>, end: Ptr<u8>, mut copy: u32) -> i32 {
        let mut state: Ptr<InflateState> = Ptr::null();
        let mut dist: u32 = 0;
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        if self.external.c.memory.get(state.window()).is_null() {
            let value = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), 1_u32 << self.external.c.memory.get(state.wbits()), 1).cast::<u8>();
            self.external.c.memory.set(state.window(), value);
            if self.external.c.memory.get(state.window()).is_null() {
                return 1;
            }
        }
        if self.external.c.memory.get(state.wsize()) == 0 {
            self.external.c.memory.set(state.wsize(), 1_u32 << self.external.c.memory.get(state.wbits()));
            self.external.c.memory.set(state.wnext(), 0);
            self.external.c.memory.set(state.whave(), 0);
        }
        if copy >= self.external.c.memory.get(state.wsize()) {
            self.external.c.memory.memcpy(self.external.c.memory.get(state.window()).cast::<Void>(), end.at(-(self.external.c.memory.get(state.wsize()) as i64)).cast::<Void>(), self.external.c.memory.get(state.wsize()) as u64);
            self.external.c.memory.set(state.wnext(), 0);
            self.external.c.memory.set(state.whave(), self.external.c.memory.get(state.wsize()));
        } else {
            dist = self.external.c.memory.get(state.wsize()).wrapping_sub(self.external.c.memory.get(state.wnext()));
            if dist > copy {
                dist = copy;
            }
            self.external.c.memory.memcpy(self.external.c.memory.get(state.window()).at(self.external.c.memory.get(state.wnext())).cast::<Void>(), end.at(-(copy as i64)).cast::<Void>(), dist as u64);
            copy = copy.wrapping_sub(dist);
            if copy != 0 {
                self.external.c.memory.memcpy(self.external.c.memory.get(state.window()).cast::<Void>(), end.at(-(copy as i64)).cast::<Void>(), copy as u64);
                self.external.c.memory.set(state.wnext(), copy);
                self.external.c.memory.set(state.whave(), self.external.c.memory.get(state.wsize()));
            } else {
                self.external.c.memory.set(state.wnext(), self.external.c.memory.get(state.wnext()).wrapping_add(dist));
                if self.external.c.memory.get(state.wnext()) == self.external.c.memory.get(state.wsize()) {
                    self.external.c.memory.set(state.wnext(), 0);
                }
                if self.external.c.memory.get(state.whave()) < self.external.c.memory.get(state.wsize()) {
                    self.external.c.memory.set(state.whave(), self.external.c.memory.get(state.whave()).wrapping_add(dist));
                }
            }
        }
        0
    }

    pub(crate) fn inflate(&mut self, strm: Ptr<ZStreamS>, flush: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let here = self.external.c.memory.local::<Code>(1);
        let last = self.external.c.memory.local::<Code>(1);
        let hbuf = self.external.c.memory.local::<u8>(4);
        let mut state: Ptr<InflateState> = Ptr::null();
        let mut next: Ptr<u8> = Ptr::null();
        let mut put: Ptr<u8> = Ptr::null();
        let mut have: u32 = 0;
        let mut left: u32 = 0;
        let mut hold: u64 = 0;
        let mut bits: u32 = 0;
        let mut in_: u32 = 0;
        let mut out: u32 = 0;
        let mut copy: u32 = 0;
        let mut from: Ptr<u8> = Ptr::null();
        let mut len: u32 = 0;
        let mut ret: i32 = 0;
        if self.inflateStateCheck(strm) != 0 || self.external.c.memory.get(strm.next_out()).is_null() || self.external.c.memory.get(strm.next_in()).is_null() && self.external.c.memory.get(strm.avail_in()) != 0 {
            self.external.c.memory.leave(frame);
            return -2;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        if self.external.c.memory.get(state.mode()) == 16191 {
            self.external.c.memory.set(state.mode(), 16192);
        }
        put = self.external.c.memory.get(strm.next_out());
        left = self.external.c.memory.get(strm.avail_out());
        next = self.external.c.memory.get(strm.next_in());
        have = self.external.c.memory.get(strm.avail_in());
        hold = self.external.c.memory.get(state.hold());
        bits = self.external.c.memory.get(state.bits());
        in_ = have;
        out = left;
        ret = 0;
        'inf_leave: {
            loop {
                'select: {
                    let entry = match self.external.c.memory.get(state.mode()) {
                        16180 => 0,
                        16181 => 1,
                        16182 => 2,
                        16183 => 3,
                        16184 => 4,
                        16185 => 5,
                        16186 => 6,
                        16187 => 7,
                        16188 => 8,
                        16189 => 9,
                        16190 => 10,
                        16191 => 11,
                        16192 => 12,
                        16193 => 13,
                        16194 => 14,
                        16195 => 15,
                        16196 => 16,
                        16197 => 17,
                        16198 => 18,
                        16199 => 19,
                        16200 => 20,
                        16201 => 21,
                        16202 => 22,
                        16203 => 23,
                        16204 => 24,
                        16205 => 25,
                        16206 => 26,
                        16207 => 27,
                        16208 => 28,
                        16209 => 29,
                        16210 => 30,
                        16211 => 31,
                        _ => 31,
                    };
                    if entry <= 0 {
                        if self.external.c.memory.get(state.wrap()) == 0 {
                            self.external.c.memory.set(state.mode(), 16192);
                            break 'select;
                        }
                        while bits < 16 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old = next;
                                next = old.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        if self.external.c.memory.get(state.wrap()) & 2 != 0 && hold == 35615 {
                            if self.external.c.memory.get(state.wbits()) == 0 {
                                self.external.c.memory.set(state.wbits(), 15);
                            }
                            let value = self.crc32(0, Ptr::null(), 0);
                            self.external.c.memory.set(state.check(), value);
                            {
                                self.external.c.memory.set(hbuf, hold as u8);
                                self.external.c.memory.set(hbuf.at(1), (hold >> 8) as u8);
                                let value_2 = self.crc32(self.external.c.memory.get(state.check()), hbuf, 2);
                                self.external.c.memory.set(state.check(), value_2);
                            }
                            hold = 0;
                            bits = 0;
                            self.external.c.memory.set(state.mode(), 16181);
                            break 'select;
                        }
                        if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).done(), -1);
                        }
                        if self.external.c.memory.get(state.wrap()) & 1 == 0 || (((hold as u32 & 255) << 8) as u64).wrapping_add(hold >> 8) % 31 != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"incorrect header check"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        if hold as u32 & 15 != 8 {
                            self.external.c.memory.set(strm.msg(), c!(b"unknown compression method"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        hold >>= 4;
                        bits = bits.wrapping_sub(4);
                        len = (hold as u32 & 15).wrapping_add(8);
                        if self.external.c.memory.get(state.wbits()) == 0 {
                            self.external.c.memory.set(state.wbits(), len);
                        }
                        if len > 15 || len > self.external.c.memory.get(state.wbits()) {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid window size"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.dmax(), 1_u32 << len);
                        self.external.c.memory.set(state.flags(), 0);
                        let value_3 = self.adler32(0, Ptr::null(), 0);
                        self.external.c.memory.set(state.check(), value_3);
                        self.external.c.memory.set(strm.adler(), value_3);
                        self.external.c.memory.set(state.mode(), (if hold & 512 != 0 { 16189 } else { 16191 }) as u32);
                        hold = 0;
                        bits = 0;
                        break 'select;
                    }
                    if entry <= 1 {
                        while bits < 16 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_2 = next;
                                next = old_2.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_2) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        self.external.c.memory.set(state.flags(), hold as i32);
                        if self.external.c.memory.get(state.flags()) & 255 != 8 {
                            self.external.c.memory.set(strm.msg(), c!(b"unknown compression method"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        if self.external.c.memory.get(state.flags()) & 57344 != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"unknown header flags set"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).text(), (hold >> 8 & 1) as i32);
                        }
                        if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                            {
                                self.external.c.memory.set(hbuf, hold as u8);
                                self.external.c.memory.set(hbuf.at(1), (hold >> 8) as u8);
                                let value_4 = self.crc32(self.external.c.memory.get(state.check()), hbuf, 2);
                                self.external.c.memory.set(state.check(), value_4);
                            }
                        }
                        hold = 0;
                        bits = 0;
                        self.external.c.memory.set(state.mode(), 16182);
                    }
                    if entry <= 2 {
                        while bits < 32 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_3 = next;
                                next = old_3.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_3) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).time(), hold);
                        }
                        if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                            {
                                self.external.c.memory.set(hbuf, hold as u8);
                                self.external.c.memory.set(hbuf.at(1), (hold >> 8) as u8);
                                self.external.c.memory.set(hbuf.at(2), (hold >> 16) as u8);
                                self.external.c.memory.set(hbuf.at(3), (hold >> 24) as u8);
                                let value_5 = self.crc32(self.external.c.memory.get(state.check()), hbuf, 4);
                                self.external.c.memory.set(state.check(), value_5);
                            }
                        }
                        hold = 0;
                        bits = 0;
                        self.external.c.memory.set(state.mode(), 16183);
                    }
                    if entry <= 3 {
                        while bits < 16 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_4 = next;
                                next = old_4.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_4) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).xflags(), (hold & 255) as i32);
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).os(), (hold >> 8) as i32);
                        }
                        if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                            {
                                self.external.c.memory.set(hbuf, hold as u8);
                                self.external.c.memory.set(hbuf.at(1), (hold >> 8) as u8);
                                let value_6 = self.crc32(self.external.c.memory.get(state.check()), hbuf, 2);
                                self.external.c.memory.set(state.check(), value_6);
                            }
                        }
                        hold = 0;
                        bits = 0;
                        self.external.c.memory.set(state.mode(), 16184);
                    }
                    if entry <= 4 {
                        if self.external.c.memory.get(state.flags()) & 1024 != 0 {
                            while bits < 16 {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_5 = next;
                                    next = old_5.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_5) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            self.external.c.memory.set(state.length(), hold as u32);
                            if !self.external.c.memory.get(state.head()).is_null() {
                                self.external.c.memory.set(self.external.c.memory.get(state.head()).extra_len(), hold as u32);
                            }
                            if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                                {
                                    self.external.c.memory.set(hbuf, hold as u8);
                                    self.external.c.memory.set(hbuf.at(1), (hold >> 8) as u8);
                                    let value_7 = self.crc32(self.external.c.memory.get(state.check()), hbuf, 2);
                                    self.external.c.memory.set(state.check(), value_7);
                                }
                            }
                            hold = 0;
                            bits = 0;
                        } else if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).extra(), Ptr::null());
                        }
                        self.external.c.memory.set(state.mode(), 16185);
                    }
                    if entry <= 5 {
                        if self.external.c.memory.get(state.flags()) & 1024 != 0 {
                            copy = self.external.c.memory.get(state.length());
                            if copy > have {
                                copy = have;
                            }
                            if copy != 0 {
                                if !self.external.c.memory.get(state.head()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(state.head()).extra()).is_null() && {
                                    len = self.external.c.memory.get(self.external.c.memory.get(state.head()).extra_len()).wrapping_sub(self.external.c.memory.get(state.length()));
                                    len < self.external.c.memory.get(self.external.c.memory.get(state.head()).extra_max())
                                } {
                                    self.external.c.memory.memcpy(self.external.c.memory.get(self.external.c.memory.get(state.head()).extra()).at(len).cast::<Void>(), next.cast::<Void>(), (if len.wrapping_add(copy) > self.external.c.memory.get(self.external.c.memory.get(state.head()).extra_max()) { self.external.c.memory.get(self.external.c.memory.get(state.head()).extra_max()).wrapping_sub(len) } else { copy }) as u64);
                                }
                                if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                                    let value_8 = self.crc32(self.external.c.memory.get(state.check()), next, copy);
                                    self.external.c.memory.set(state.check(), value_8);
                                }
                                have = have.wrapping_sub(copy);
                                next = next.at(copy);
                                self.external.c.memory.set(state.length(), self.external.c.memory.get(state.length()).wrapping_sub(copy));
                            }
                            if self.external.c.memory.get(state.length()) != 0 {
                                break 'inf_leave;
                            }
                        }
                        self.external.c.memory.set(state.length(), 0);
                        self.external.c.memory.set(state.mode(), 16186);
                    }
                    if entry <= 6 {
                        if self.external.c.memory.get(state.flags()) & 2048 != 0 {
                            if have == 0 {
                                break 'inf_leave;
                            }
                            copy = 0;
                            loop {
                                let old_6 = copy;
                                copy = old_6.wrapping_add(1);
                                len = self.external.c.memory.get(next.at(old_6)) as u32;
                                if !self.external.c.memory.get(state.head()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(state.head()).name()).is_null() && self.external.c.memory.get(state.length()) < self.external.c.memory.get(self.external.c.memory.get(state.head()).name_max()) {
                                    let old_7 = self.external.c.memory.get(state.length());
                                    self.external.c.memory.set(state.length(), old_7.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(state.head()).name()).at(old_7), len as u8);
                                }
                                if !(len != 0 && copy < have) {
                                    break;
                                }
                            }
                            if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                                let value_9 = self.crc32(self.external.c.memory.get(state.check()), next, copy);
                                self.external.c.memory.set(state.check(), value_9);
                            }
                            have = have.wrapping_sub(copy);
                            next = next.at(copy);
                            if len != 0 {
                                break 'inf_leave;
                            }
                        } else if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).name(), Ptr::null());
                        }
                        self.external.c.memory.set(state.length(), 0);
                        self.external.c.memory.set(state.mode(), 16187);
                    }
                    if entry <= 7 {
                        if self.external.c.memory.get(state.flags()) & 4096 != 0 {
                            if have == 0 {
                                break 'inf_leave;
                            }
                            copy = 0;
                            loop {
                                let old_8 = copy;
                                copy = old_8.wrapping_add(1);
                                len = self.external.c.memory.get(next.at(old_8)) as u32;
                                if !self.external.c.memory.get(state.head()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(state.head()).comment()).is_null() && self.external.c.memory.get(state.length()) < self.external.c.memory.get(self.external.c.memory.get(state.head()).comm_max()) {
                                    let old_9 = self.external.c.memory.get(state.length());
                                    self.external.c.memory.set(state.length(), old_9.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(state.head()).comment()).at(old_9), len as u8);
                                }
                                if !(len != 0 && copy < have) {
                                    break;
                                }
                            }
                            if self.external.c.memory.get(state.flags()) & 512 != 0 && self.external.c.memory.get(state.wrap()) & 4 != 0 {
                                let value_10 = self.crc32(self.external.c.memory.get(state.check()), next, copy);
                                self.external.c.memory.set(state.check(), value_10);
                            }
                            have = have.wrapping_sub(copy);
                            next = next.at(copy);
                            if len != 0 {
                                break 'inf_leave;
                            }
                        } else if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).comment(), Ptr::null());
                        }
                        self.external.c.memory.set(state.mode(), 16188);
                    }
                    if entry <= 8 {
                        if self.external.c.memory.get(state.flags()) & 512 != 0 {
                            while bits < 16 {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_10 = next;
                                    next = old_10.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_10) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            if self.external.c.memory.get(state.wrap()) & 4 != 0 && hold != self.external.c.memory.get(state.check()) & 65535 {
                                self.external.c.memory.set(strm.msg(), c!(b"header crc mismatch"));
                                self.external.c.memory.set(state.mode(), 16209);
                                break 'select;
                            }
                            hold = 0;
                            bits = 0;
                        }
                        if !self.external.c.memory.get(state.head()).is_null() {
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).hcrc(), self.external.c.memory.get(state.flags()) >> 9 & 1);
                            self.external.c.memory.set(self.external.c.memory.get(state.head()).done(), 1);
                        }
                        let value_11 = self.crc32(0, Ptr::null(), 0);
                        self.external.c.memory.set(state.check(), value_11);
                        self.external.c.memory.set(strm.adler(), value_11);
                        self.external.c.memory.set(state.mode(), 16191);
                        break 'select;
                    }
                    if entry <= 9 {
                        while bits < 32 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_11 = next;
                                next = old_11.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_11) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        let value_12 = (hold >> 24 & 255).wrapping_add(hold >> 8 & 65280).wrapping_add((hold & 65280) << 8).wrapping_add((hold & 255) << 24);
                        self.external.c.memory.set(state.check(), value_12);
                        self.external.c.memory.set(strm.adler(), value_12);
                        hold = 0;
                        bits = 0;
                        self.external.c.memory.set(state.mode(), 16190);
                    }
                    if entry <= 10 {
                        if self.external.c.memory.get(state.havedict()) == 0 {
                            self.external.c.memory.set(strm.next_out(), put);
                            self.external.c.memory.set(strm.avail_out(), left);
                            self.external.c.memory.set(strm.next_in(), next);
                            self.external.c.memory.set(strm.avail_in(), have);
                            self.external.c.memory.set(state.hold(), hold);
                            self.external.c.memory.set(state.bits(), bits);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        let value_13 = self.adler32(0, Ptr::null(), 0);
                        self.external.c.memory.set(state.check(), value_13);
                        self.external.c.memory.set(strm.adler(), value_13);
                        self.external.c.memory.set(state.mode(), 16191);
                    }
                    if entry <= 11 {
                        if flush == 5 || flush == 6 {
                            break 'inf_leave;
                        }
                    }
                    if entry <= 12 {
                        if self.external.c.memory.get(state.last()) != 0 {
                            hold >>= bits & 7;
                            bits = bits.wrapping_sub(bits & 7);
                            self.external.c.memory.set(state.mode(), 16206);
                            break 'select;
                        }
                        while bits < 3 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_12 = next;
                                next = old_12.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_12) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        self.external.c.memory.set(state.last(), (hold as u32 & 1) as i32);
                        hold >>= 1;
                        bits = bits.wrapping_sub(1);
                        match hold as u32 & 3 {
                            0 => {
                                self.external.c.memory.set(state.mode(), 16193);
                            }
                            1 => {
                                self.fixedtables(state);
                                self.external.c.memory.set(state.mode(), 16199);
                                if flush == 6 {
                                    hold >>= 2;
                                    bits = bits.wrapping_sub(2);
                                    break 'inf_leave;
                                }
                            }
                            2 => {
                                self.external.c.memory.set(state.mode(), 16196);
                            }
                            3 => {
                                self.external.c.memory.set(strm.msg(), c!(b"invalid block type"));
                                self.external.c.memory.set(state.mode(), 16209);
                            }
                            _ => {}
                        }
                        hold >>= 2;
                        bits = bits.wrapping_sub(2);
                        break 'select;
                    }
                    if entry <= 13 {
                        hold >>= bits & 7;
                        bits = bits.wrapping_sub(bits & 7);
                        while bits < 32 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_13 = next;
                                next = old_13.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_13) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        if hold & 65535 != hold >> 16 ^ 65535 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid stored block lengths"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.length(), hold as u32 & 65535);
                        hold = 0;
                        bits = 0;
                        self.external.c.memory.set(state.mode(), 16194);
                        if flush == 6 {
                            break 'inf_leave;
                        }
                    }
                    if entry <= 14 {
                        self.external.c.memory.set(state.mode(), 16195);
                    }
                    if entry <= 15 {
                        copy = self.external.c.memory.get(state.length());
                        if copy != 0 {
                            if copy > have {
                                copy = have;
                            }
                            if copy > left {
                                copy = left;
                            }
                            if copy == 0 {
                                break 'inf_leave;
                            }
                            self.external.c.memory.memcpy(put.cast::<Void>(), next.cast::<Void>(), copy as u64);
                            have = have.wrapping_sub(copy);
                            next = next.at(copy);
                            left = left.wrapping_sub(copy);
                            put = put.at(copy);
                            self.external.c.memory.set(state.length(), self.external.c.memory.get(state.length()).wrapping_sub(copy));
                            break 'select;
                        }
                        self.external.c.memory.set(state.mode(), 16191);
                        break 'select;
                    }
                    if entry <= 16 {
                        while bits < 14 {
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_14 = next;
                                next = old_14.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_14) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        self.external.c.memory.set(state.nlen(), (hold as u32 & 31).wrapping_add(257));
                        hold >>= 5;
                        bits = bits.wrapping_sub(5);
                        self.external.c.memory.set(state.ndist(), (hold as u32 & 31).wrapping_add(1));
                        hold >>= 5;
                        bits = bits.wrapping_sub(5);
                        self.external.c.memory.set(state.ncode(), (hold as u32 & 15).wrapping_add(4));
                        hold >>= 4;
                        bits = bits.wrapping_sub(4);
                        if self.external.c.memory.get(state.nlen()) > 286 || self.external.c.memory.get(state.ndist()) > 30 {
                            self.external.c.memory.set(strm.msg(), c!(b"too many length or distance symbols"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.have(), 0);
                        self.external.c.memory.set(state.mode(), 16197);
                    }
                    if entry <= 17 {
                        while self.external.c.memory.get(state.have()) < self.external.c.memory.get(state.ncode()) {
                            while bits < 3 {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_15 = next;
                                    next = old_15.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_15) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            let old_16 = self.external.c.memory.get(state.have());
                            self.external.c.memory.set(state.have(), old_16.wrapping_add(1));
                            self.external.c.memory.set(state.lens().at(self.external.c.memory.get(self.external.c.inflate_order.at(old_16))), (hold as u32 & 7) as u16);
                            hold >>= 3;
                            bits = bits.wrapping_sub(3);
                        }
                        while self.external.c.memory.get(state.have()) < 19 {
                            let old_17 = self.external.c.memory.get(state.have());
                            self.external.c.memory.set(state.have(), old_17.wrapping_add(1));
                            self.external.c.memory.set(state.lens().at(self.external.c.memory.get(self.external.c.inflate_order.at(old_17))), 0);
                        }
                        self.external.c.memory.set(state.next(), state.codes());
                        self.external.c.memory.set(state.lencode(), self.external.c.memory.get(state.next()));
                        self.external.c.memory.set(state.lenbits(), 7);
                        ret = self.inflate_table(0, state.lens(), 19, state.next(), state.lenbits(), state.work());
                        if ret != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid code lengths set"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.have(), 0);
                        self.external.c.memory.set(state.mode(), 16198);
                    }
                    if entry <= 18 {
                        while self.external.c.memory.get(state.have()) < self.external.c.memory.get(state.nlen()).wrapping_add(self.external.c.memory.get(state.ndist())) {
                            loop {
                                self.external.c.memory.copy(here, self.external.c.memory.get(state.lencode()).at(hold as u32 & (1_u32 << self.external.c.memory.get(state.lenbits())).wrapping_sub(1)));
                                if (self.external.c.memory.get(here.bits()) as u32) <= bits {
                                    break;
                                }
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_18 = next;
                                    next = old_18.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_18) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            if (self.external.c.memory.get(here.val()) as i32) < 16 {
                                hold >>= self.external.c.memory.get(here.bits()) as i32;
                                bits = bits.wrapping_sub(self.external.c.memory.get(here.bits()) as u32);
                                let old_19 = self.external.c.memory.get(state.have());
                                self.external.c.memory.set(state.have(), old_19.wrapping_add(1));
                                self.external.c.memory.set(state.lens().at(old_19), self.external.c.memory.get(here.val()));
                            } else {
                                if self.external.c.memory.get(here.val()) as i32 == 16 {
                                    while bits < (self.external.c.memory.get(here.bits()) as i32 + 2) as u32 {
                                        {
                                            if have == 0 {
                                                break 'inf_leave;
                                            }
                                            have = have.wrapping_sub(1);
                                            let old_20 = next;
                                            next = old_20.at(1);
                                            hold = hold.wrapping_add((self.external.c.memory.get(old_20) as u64) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                    }
                                    hold >>= self.external.c.memory.get(here.bits()) as i32;
                                    bits = bits.wrapping_sub(self.external.c.memory.get(here.bits()) as u32);
                                    if self.external.c.memory.get(state.have()) == 0 {
                                        self.external.c.memory.set(strm.msg(), c!(b"invalid bit length repeat"));
                                        self.external.c.memory.set(state.mode(), 16209);
                                        break;
                                    }
                                    len = self.external.c.memory.get(state.lens().at(self.external.c.memory.get(state.have()).wrapping_sub(1))) as u32;
                                    copy = 3_u32.wrapping_add(hold as u32 & 3);
                                    hold >>= 2;
                                    bits = bits.wrapping_sub(2);
                                } else if self.external.c.memory.get(here.val()) as i32 == 17 {
                                    while bits < (self.external.c.memory.get(here.bits()) as i32 + 3) as u32 {
                                        {
                                            if have == 0 {
                                                break 'inf_leave;
                                            }
                                            have = have.wrapping_sub(1);
                                            let old_21 = next;
                                            next = old_21.at(1);
                                            hold = hold.wrapping_add((self.external.c.memory.get(old_21) as u64) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                    }
                                    hold >>= self.external.c.memory.get(here.bits()) as i32;
                                    bits = bits.wrapping_sub(self.external.c.memory.get(here.bits()) as u32);
                                    len = 0;
                                    copy = 3_u32.wrapping_add(hold as u32 & 7);
                                    hold >>= 3;
                                    bits = bits.wrapping_sub(3);
                                } else {
                                    while bits < (self.external.c.memory.get(here.bits()) as i32 + 7) as u32 {
                                        {
                                            if have == 0 {
                                                break 'inf_leave;
                                            }
                                            have = have.wrapping_sub(1);
                                            let old_22 = next;
                                            next = old_22.at(1);
                                            hold = hold.wrapping_add((self.external.c.memory.get(old_22) as u64) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                    }
                                    hold >>= self.external.c.memory.get(here.bits()) as i32;
                                    bits = bits.wrapping_sub(self.external.c.memory.get(here.bits()) as u32);
                                    len = 0;
                                    copy = 11_u32.wrapping_add(hold as u32 & 127);
                                    hold >>= 7;
                                    bits = bits.wrapping_sub(7);
                                }
                                if self.external.c.memory.get(state.have()).wrapping_add(copy) > self.external.c.memory.get(state.nlen()).wrapping_add(self.external.c.memory.get(state.ndist())) {
                                    self.external.c.memory.set(strm.msg(), c!(b"invalid bit length repeat"));
                                    self.external.c.memory.set(state.mode(), 16209);
                                    break;
                                }
                                while {
                                    let old_23 = copy;
                                    copy = old_23.wrapping_sub(1);
                                    old_23 != 0
                                } {
                                    let old_24 = self.external.c.memory.get(state.have());
                                    self.external.c.memory.set(state.have(), old_24.wrapping_add(1));
                                    self.external.c.memory.set(state.lens().at(old_24), len as u16);
                                }
                            }
                        }
                        if self.external.c.memory.get(state.mode()) == 16209 {
                            break 'select;
                        }
                        if self.external.c.memory.get(state.lens().at(256)) as i32 == 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid code -- missing end-of-block"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.next(), state.codes());
                        self.external.c.memory.set(state.lencode(), self.external.c.memory.get(state.next()));
                        self.external.c.memory.set(state.lenbits(), 9);
                        ret = self.inflate_table(1, state.lens(), self.external.c.memory.get(state.nlen()), state.next(), state.lenbits(), state.work());
                        if ret != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid literal/lengths set"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.distcode(), self.external.c.memory.get(state.next()));
                        self.external.c.memory.set(state.distbits(), 6);
                        ret = self.inflate_table(2, state.lens().at(self.external.c.memory.get(state.nlen())), self.external.c.memory.get(state.ndist()), state.next(), state.distbits(), state.work());
                        if ret != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid distances set"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.mode(), 16199);
                        if flush == 6 {
                            break 'inf_leave;
                        }
                    }
                    if entry <= 19 {
                        self.external.c.memory.set(state.mode(), 16200);
                    }
                    if entry <= 20 {
                        if have >= 6 && left >= 258 {
                            self.external.c.memory.set(strm.next_out(), put);
                            self.external.c.memory.set(strm.avail_out(), left);
                            self.external.c.memory.set(strm.next_in(), next);
                            self.external.c.memory.set(strm.avail_in(), have);
                            self.external.c.memory.set(state.hold(), hold);
                            self.external.c.memory.set(state.bits(), bits);
                            self.inflate_fast(strm, out);
                            put = self.external.c.memory.get(strm.next_out());
                            left = self.external.c.memory.get(strm.avail_out());
                            next = self.external.c.memory.get(strm.next_in());
                            have = self.external.c.memory.get(strm.avail_in());
                            hold = self.external.c.memory.get(state.hold());
                            bits = self.external.c.memory.get(state.bits());
                            if self.external.c.memory.get(state.mode()) == 16191 {
                                self.external.c.memory.set(state.back(), -1);
                            }
                            break 'select;
                        }
                        self.external.c.memory.set(state.back(), 0);
                        loop {
                            self.external.c.memory.copy(here, self.external.c.memory.get(state.lencode()).at(hold as u32 & (1_u32 << self.external.c.memory.get(state.lenbits())).wrapping_sub(1)));
                            if (self.external.c.memory.get(here.bits()) as u32) <= bits {
                                break;
                            }
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_25 = next;
                                next = old_25.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_25) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        if self.external.c.memory.get(here.op()) as i32 != 0 && self.external.c.memory.get(here.op()) as i32 & 240 == 0 {
                            self.external.c.memory.copy(last, here);
                            loop {
                                self.external.c.memory.copy(here, self.external.c.memory.get(state.lencode()).at((self.external.c.memory.get(last.val()) as u32).wrapping_add((hold as u32 & (1_u32 << self.external.c.memory.get(last.bits()) as i32 + self.external.c.memory.get(last.op()) as i32).wrapping_sub(1)) >> self.external.c.memory.get(last.bits()) as i32)));
                                if ((self.external.c.memory.get(last.bits()) as i32 + self.external.c.memory.get(here.bits()) as i32) as u32) <= bits {
                                    break;
                                }
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_26 = next;
                                    next = old_26.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_26) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            hold >>= self.external.c.memory.get(last.bits()) as i32;
                            bits = bits.wrapping_sub(self.external.c.memory.get(last.bits()) as u32);
                            self.external.c.memory.set(state.back(), self.external.c.memory.get(state.back()) + self.external.c.memory.get(last.bits()) as i32);
                        }
                        hold >>= self.external.c.memory.get(here.bits()) as i32;
                        bits = bits.wrapping_sub(self.external.c.memory.get(here.bits()) as u32);
                        self.external.c.memory.set(state.back(), self.external.c.memory.get(state.back()) + self.external.c.memory.get(here.bits()) as i32);
                        self.external.c.memory.set(state.length(), self.external.c.memory.get(here.val()) as u32);
                        if self.external.c.memory.get(here.op()) as i32 == 0 {
                            self.external.c.memory.set(state.mode(), 16205);
                            break 'select;
                        }
                        if self.external.c.memory.get(here.op()) as i32 & 32 != 0 {
                            self.external.c.memory.set(state.back(), -1);
                            self.external.c.memory.set(state.mode(), 16191);
                            break 'select;
                        }
                        if self.external.c.memory.get(here.op()) as i32 & 64 != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid literal/length code"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.extra(), self.external.c.memory.get(here.op()) as u32 & 15);
                        self.external.c.memory.set(state.mode(), 16201);
                    }
                    if entry <= 21 {
                        if self.external.c.memory.get(state.extra()) != 0 {
                            while bits < self.external.c.memory.get(state.extra()) {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_27 = next;
                                    next = old_27.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_27) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            self.external.c.memory.set(state.length(), self.external.c.memory.get(state.length()).wrapping_add(hold as u32 & (1_u32 << self.external.c.memory.get(state.extra())).wrapping_sub(1)));
                            hold >>= self.external.c.memory.get(state.extra());
                            bits = bits.wrapping_sub(self.external.c.memory.get(state.extra()));
                            self.external.c.memory.set(state.back(), (self.external.c.memory.get(state.back()) as u32).wrapping_add(self.external.c.memory.get(state.extra())) as i32);
                        }
                        self.external.c.memory.set(state.was(), self.external.c.memory.get(state.length()));
                        self.external.c.memory.set(state.mode(), 16202);
                    }
                    if entry <= 22 {
                        loop {
                            self.external.c.memory.copy(here, self.external.c.memory.get(state.distcode()).at(hold as u32 & (1_u32 << self.external.c.memory.get(state.distbits())).wrapping_sub(1)));
                            if (self.external.c.memory.get(here.bits()) as u32) <= bits {
                                break;
                            }
                            {
                                if have == 0 {
                                    break 'inf_leave;
                                }
                                have = have.wrapping_sub(1);
                                let old_28 = next;
                                next = old_28.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_28) as u64) << bits);
                                bits = bits.wrapping_add(8);
                            }
                        }
                        if self.external.c.memory.get(here.op()) as i32 & 240 == 0 {
                            self.external.c.memory.copy(last, here);
                            loop {
                                self.external.c.memory.copy(here, self.external.c.memory.get(state.distcode()).at((self.external.c.memory.get(last.val()) as u32).wrapping_add((hold as u32 & (1_u32 << self.external.c.memory.get(last.bits()) as i32 + self.external.c.memory.get(last.op()) as i32).wrapping_sub(1)) >> self.external.c.memory.get(last.bits()) as i32)));
                                if ((self.external.c.memory.get(last.bits()) as i32 + self.external.c.memory.get(here.bits()) as i32) as u32) <= bits {
                                    break;
                                }
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_29 = next;
                                    next = old_29.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_29) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            hold >>= self.external.c.memory.get(last.bits()) as i32;
                            bits = bits.wrapping_sub(self.external.c.memory.get(last.bits()) as u32);
                            self.external.c.memory.set(state.back(), self.external.c.memory.get(state.back()) + self.external.c.memory.get(last.bits()) as i32);
                        }
                        hold >>= self.external.c.memory.get(here.bits()) as i32;
                        bits = bits.wrapping_sub(self.external.c.memory.get(here.bits()) as u32);
                        self.external.c.memory.set(state.back(), self.external.c.memory.get(state.back()) + self.external.c.memory.get(here.bits()) as i32);
                        if self.external.c.memory.get(here.op()) as i32 & 64 != 0 {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid distance code"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'select;
                        }
                        self.external.c.memory.set(state.offset(), self.external.c.memory.get(here.val()) as u32);
                        self.external.c.memory.set(state.extra(), self.external.c.memory.get(here.op()) as u32 & 15);
                        self.external.c.memory.set(state.mode(), 16203);
                    }
                    if entry <= 23 {
                        if self.external.c.memory.get(state.extra()) != 0 {
                            while bits < self.external.c.memory.get(state.extra()) {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_30 = next;
                                    next = old_30.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_30) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            self.external.c.memory.set(state.offset(), self.external.c.memory.get(state.offset()).wrapping_add(hold as u32 & (1_u32 << self.external.c.memory.get(state.extra())).wrapping_sub(1)));
                            hold >>= self.external.c.memory.get(state.extra());
                            bits = bits.wrapping_sub(self.external.c.memory.get(state.extra()));
                            self.external.c.memory.set(state.back(), (self.external.c.memory.get(state.back()) as u32).wrapping_add(self.external.c.memory.get(state.extra())) as i32);
                        }
                        self.external.c.memory.set(state.mode(), 16204);
                    }
                    if entry <= 24 {
                        if left == 0 {
                            break 'inf_leave;
                        }
                        copy = out.wrapping_sub(left);
                        if self.external.c.memory.get(state.offset()) > copy {
                            copy = self.external.c.memory.get(state.offset()).wrapping_sub(copy);
                            if copy > self.external.c.memory.get(state.whave()) {
                                if self.external.c.memory.get(state.sane()) != 0 {
                                    self.external.c.memory.set(strm.msg(), c!(b"invalid distance too far back"));
                                    self.external.c.memory.set(state.mode(), 16209);
                                    break 'select;
                                }
                            }
                            if copy > self.external.c.memory.get(state.wnext()) {
                                copy = copy.wrapping_sub(self.external.c.memory.get(state.wnext()));
                                from = self.external.c.memory.get(state.window()).at(self.external.c.memory.get(state.wsize()).wrapping_sub(copy));
                            } else {
                                from = self.external.c.memory.get(state.window()).at(self.external.c.memory.get(state.wnext()).wrapping_sub(copy));
                            }
                            if copy > self.external.c.memory.get(state.length()) {
                                copy = self.external.c.memory.get(state.length());
                            }
                        } else {
                            from = put.at(-(self.external.c.memory.get(state.offset()) as i64));
                            copy = self.external.c.memory.get(state.length());
                        }
                        if copy > left {
                            copy = left;
                        }
                        left = left.wrapping_sub(copy);
                        self.external.c.memory.set(state.length(), self.external.c.memory.get(state.length()).wrapping_sub(copy));
                        loop {
                            let old_31 = from;
                            from = old_31.at(1);
                            let old_32 = put;
                            put = old_32.at(1);
                            self.external.c.memory.set(old_32, self.external.c.memory.get(old_31));
                            copy = copy.wrapping_sub(1);
                            if copy == 0 {
                                break;
                            }
                        }
                        if self.external.c.memory.get(state.length()) == 0 {
                            self.external.c.memory.set(state.mode(), 16200);
                        }
                        break 'select;
                    }
                    if entry <= 25 {
                        if left == 0 {
                            break 'inf_leave;
                        }
                        let old_33 = put;
                        put = old_33.at(1);
                        self.external.c.memory.set(old_33, self.external.c.memory.get(state.length()) as u8);
                        left = left.wrapping_sub(1);
                        self.external.c.memory.set(state.mode(), 16200);
                        break 'select;
                    }
                    if entry <= 26 {
                        if self.external.c.memory.get(state.wrap()) != 0 {
                            while bits < 32 {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_34 = next;
                                    next = old_34.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_34) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            out = out.wrapping_sub(left);
                            self.external.c.memory.set(strm.total_out(), self.external.c.memory.get(strm.total_out()).wrapping_add(out as u64));
                            self.external.c.memory.set(state.total(), self.external.c.memory.get(state.total()).wrapping_add(out as u64));
                            if self.external.c.memory.get(state.wrap()) & 4 != 0 && out != 0 {
                                let value_14 = if self.external.c.memory.get(state.flags()) != 0 { self.crc32(self.external.c.memory.get(state.check()), put.at(-(out as i64)), out) } else { self.adler32(self.external.c.memory.get(state.check()), put.at(-(out as i64)), out) };
                                self.external.c.memory.set(state.check(), value_14);
                                self.external.c.memory.set(strm.adler(), value_14);
                            }
                            out = left;
                            if self.external.c.memory.get(state.wrap()) & 4 != 0 && (if self.external.c.memory.get(state.flags()) != 0 { hold } else { (hold >> 24 & 255).wrapping_add(hold >> 8 & 65280).wrapping_add((hold & 65280) << 8).wrapping_add((hold & 255) << 24) }) != self.external.c.memory.get(state.check()) {
                                self.external.c.memory.set(strm.msg(), c!(b"incorrect data check"));
                                self.external.c.memory.set(state.mode(), 16209);
                                break 'select;
                            }
                            hold = 0;
                            bits = 0;
                        }
                        self.external.c.memory.set(state.mode(), 16207);
                    }
                    if entry <= 27 {
                        if self.external.c.memory.get(state.wrap()) != 0 && self.external.c.memory.get(state.flags()) != 0 {
                            while bits < 32 {
                                {
                                    if have == 0 {
                                        break 'inf_leave;
                                    }
                                    have = have.wrapping_sub(1);
                                    let old_35 = next;
                                    next = old_35.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_35) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            if self.external.c.memory.get(state.wrap()) & 4 != 0 && hold != self.external.c.memory.get(state.total()) & 4294967295 {
                                self.external.c.memory.set(strm.msg(), c!(b"incorrect length check"));
                                self.external.c.memory.set(state.mode(), 16209);
                                break 'select;
                            }
                            hold = 0;
                            bits = 0;
                        }
                        self.external.c.memory.set(state.mode(), 16208);
                    }
                    if entry <= 28 {
                        ret = 1;
                        break 'inf_leave;
                    }
                    if entry <= 29 {
                        ret = -3;
                        break 'inf_leave;
                    }
                    if entry <= 30 {
                        self.external.c.memory.leave(frame);
                        return -4;
                    }
                    if entry <= 31 {
                        self.external.c.memory.leave(frame);
                        return -2;
                    }
                }
            }
        }
        self.external.c.memory.set(strm.next_out(), put);
        self.external.c.memory.set(strm.avail_out(), left);
        self.external.c.memory.set(strm.next_in(), next);
        self.external.c.memory.set(strm.avail_in(), have);
        self.external.c.memory.set(state.hold(), hold);
        self.external.c.memory.set(state.bits(), bits);
        if self.external.c.memory.get(state.wsize()) != 0 || out != self.external.c.memory.get(strm.avail_out()) && self.external.c.memory.get(state.mode()) < 16209 && (self.external.c.memory.get(state.mode()) < 16206 || flush != 4) {
            if self.updatewindow(strm, self.external.c.memory.get(strm.next_out()), out.wrapping_sub(self.external.c.memory.get(strm.avail_out()))) != 0 {
                self.external.c.memory.set(state.mode(), 16210);
                self.external.c.memory.leave(frame);
                return -4;
            }
        }
        in_ = in_.wrapping_sub(self.external.c.memory.get(strm.avail_in()));
        out = out.wrapping_sub(self.external.c.memory.get(strm.avail_out()));
        self.external.c.memory.set(strm.total_in(), self.external.c.memory.get(strm.total_in()).wrapping_add(in_ as u64));
        self.external.c.memory.set(strm.total_out(), self.external.c.memory.get(strm.total_out()).wrapping_add(out as u64));
        self.external.c.memory.set(state.total(), self.external.c.memory.get(state.total()).wrapping_add(out as u64));
        if self.external.c.memory.get(state.wrap()) & 4 != 0 && out != 0 {
            let value_15 = if self.external.c.memory.get(state.flags()) != 0 { self.crc32(self.external.c.memory.get(state.check()), self.external.c.memory.get(strm.next_out()).at(-(out as i64)), out) } else { self.adler32(self.external.c.memory.get(state.check()), self.external.c.memory.get(strm.next_out()).at(-(out as i64)), out) };
            self.external.c.memory.set(state.check(), value_15);
            self.external.c.memory.set(strm.adler(), value_15);
        }
        self.external.c.memory.set(strm.data_type(), self.external.c.memory.get(state.bits()) as i32 + (if self.external.c.memory.get(state.last()) != 0 { 64 } else { 0 }) + (if self.external.c.memory.get(state.mode()) == 16191 { 128 } else { 0 }) + (if self.external.c.memory.get(state.mode()) == 16199 || self.external.c.memory.get(state.mode()) == 16194 { 256 } else { 0 }));
        if (in_ == 0 && out == 0 || flush == 4) && ret == 0 {
            ret = -5;
        }
        let result = ret;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn inflateEnd(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut state: Ptr<InflateState> = Ptr::null();
        if self.inflateStateCheck(strm) != 0 {
            return -2;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        if !self.external.c.memory.get(state.window()).is_null() {
            self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(state.window()).cast::<Void>());
        }
        self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(strm.state()).cast::<Void>());
        self.external.c.memory.set(strm.state(), Ptr::null());
        0
    }

    pub(crate) fn inflateValidate(&mut self, strm: Ptr<ZStreamS>, check: i32) -> i32 {
        let mut state: Ptr<InflateState> = Ptr::null();
        if self.inflateStateCheck(strm) != 0 {
            return -2;
        }
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        if check != 0 && self.external.c.memory.get(state.wrap()) != 0 {
            self.external.c.memory.set(state.wrap(), self.external.c.memory.get(state.wrap()) | 4);
        } else {
            self.external.c.memory.set(state.wrap(), self.external.c.memory.get(state.wrap()) & -5);
        }
        0
    }
}
