//! From `inffast`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn inflate_fast(&mut self, strm: Ptr<ZStreamS>, start: u32) {
        let mut state: Ptr<InflateState> = Ptr::null();
        let mut in_: Ptr<u8> = Ptr::null();
        let mut last: Ptr<u8> = Ptr::null();
        let mut out: Ptr<u8> = Ptr::null();
        let mut beg: Ptr<u8> = Ptr::null();
        let mut end: Ptr<u8> = Ptr::null();
        let mut wsize: u32 = 0;
        let mut whave: u32 = 0;
        let mut wnext: u32 = 0;
        let mut window: Ptr<u8> = Ptr::null();
        let mut hold: u64 = 0;
        let mut bits: u32 = 0;
        let mut lcode: Ptr<Code> = Ptr::null();
        let mut dcode: Ptr<Code> = Ptr::null();
        let mut lmask: u32 = 0;
        let mut dmask: u32 = 0;
        let mut here: Ptr<Code> = Ptr::null();
        let mut op: u32 = 0;
        let mut len: u32 = 0;
        let mut dist: u32 = 0;
        let mut from: Ptr<u8> = Ptr::null();
        state = self.external.c.memory.get(strm.state()).cast::<InflateState>();
        in_ = self.external.c.memory.get(strm.next_in());
        last = in_.at(self.external.c.memory.get(strm.avail_in()).wrapping_sub(5));
        out = self.external.c.memory.get(strm.next_out());
        beg = out.at(-(start.wrapping_sub(self.external.c.memory.get(strm.avail_out())) as i64));
        end = out.at(self.external.c.memory.get(strm.avail_out()).wrapping_sub(257));
        wsize = self.external.c.memory.get(state.wsize());
        whave = self.external.c.memory.get(state.whave());
        wnext = self.external.c.memory.get(state.wnext());
        window = self.external.c.memory.get(state.window());
        hold = self.external.c.memory.get(state.hold());
        bits = self.external.c.memory.get(state.bits());
        lcode = self.external.c.memory.get(state.lencode());
        dcode = self.external.c.memory.get(state.distcode());
        lmask = (1_u32 << self.external.c.memory.get(state.lenbits())).wrapping_sub(1);
        dmask = (1_u32 << self.external.c.memory.get(state.distbits())).wrapping_sub(1);
        'repeat: loop {
            if bits < 15 {
                let old = in_;
                in_ = old.at(1);
                hold = hold.wrapping_add((self.external.c.memory.get(old) as u64) << bits);
                bits = bits.wrapping_add(8);
                let old_2 = in_;
                in_ = old_2.at(1);
                hold = hold.wrapping_add((self.external.c.memory.get(old_2) as u64) << bits);
                bits = bits.wrapping_add(8);
            }
            here = lcode.at(hold & lmask as u64);
            'dolen: loop {
                op = self.external.c.memory.get(here.bits()) as u32;
                hold >>= op;
                bits = bits.wrapping_sub(op);
                op = self.external.c.memory.get(here.op()) as u32;
                if op == 0 {
                    let old_3 = out;
                    out = old_3.at(1);
                    self.external.c.memory.set(old_3, self.external.c.memory.get(here.val()) as u8);
                } else if op & 16 != 0 {
                    len = self.external.c.memory.get(here.val()) as u32;
                    op &= 15;
                    if op != 0 {
                        if bits < op {
                            let old_4 = in_;
                            in_ = old_4.at(1);
                            hold = hold.wrapping_add((self.external.c.memory.get(old_4) as u64) << bits);
                            bits = bits.wrapping_add(8);
                        }
                        len = len.wrapping_add(hold as u32 & (1_u32 << op).wrapping_sub(1));
                        hold >>= op;
                        bits = bits.wrapping_sub(op);
                    }
                    if bits < 15 {
                        let old_5 = in_;
                        in_ = old_5.at(1);
                        hold = hold.wrapping_add((self.external.c.memory.get(old_5) as u64) << bits);
                        bits = bits.wrapping_add(8);
                        let old_6 = in_;
                        in_ = old_6.at(1);
                        hold = hold.wrapping_add((self.external.c.memory.get(old_6) as u64) << bits);
                        bits = bits.wrapping_add(8);
                    }
                    here = dcode.at(hold & dmask as u64);
                    'dodist: loop {
                        op = self.external.c.memory.get(here.bits()) as u32;
                        hold >>= op;
                        bits = bits.wrapping_sub(op);
                        op = self.external.c.memory.get(here.op()) as u32;
                        if op & 16 != 0 {
                            dist = self.external.c.memory.get(here.val()) as u32;
                            op &= 15;
                            if bits < op {
                                let old_7 = in_;
                                in_ = old_7.at(1);
                                hold = hold.wrapping_add((self.external.c.memory.get(old_7) as u64) << bits);
                                bits = bits.wrapping_add(8);
                                if bits < op {
                                    let old_8 = in_;
                                    in_ = old_8.at(1);
                                    hold = hold.wrapping_add((self.external.c.memory.get(old_8) as u64) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                            }
                            dist = dist.wrapping_add(hold as u32 & (1_u32 << op).wrapping_sub(1));
                            hold >>= op;
                            bits = bits.wrapping_sub(op);
                            op = out.since(beg) as u32;
                            if dist > op {
                                op = dist.wrapping_sub(op);
                                if op > whave {
                                    if self.external.c.memory.get(state.sane()) != 0 {
                                        self.external.c.memory.set(strm.msg(), c!(b"invalid distance too far back"));
                                        self.external.c.memory.set(state.mode(), 16209);
                                        break 'repeat;
                                    }
                                }
                                from = window;
                                if wnext == 0 {
                                    from = from.at(wsize.wrapping_sub(op));
                                    if op < len {
                                        len = len.wrapping_sub(op);
                                        loop {
                                            let old_9 = from;
                                            from = old_9.at(1);
                                            let old_10 = out;
                                            out = old_10.at(1);
                                            self.external.c.memory.set(old_10, self.external.c.memory.get(old_9));
                                            op = op.wrapping_sub(1);
                                            if op == 0 {
                                                break;
                                            }
                                        }
                                        from = out.at(-(dist as i64));
                                    }
                                } else if wnext < op {
                                    from = from.at(wsize.wrapping_add(wnext).wrapping_sub(op));
                                    op = op.wrapping_sub(wnext);
                                    if op < len {
                                        len = len.wrapping_sub(op);
                                        loop {
                                            let old_11 = from;
                                            from = old_11.at(1);
                                            let old_12 = out;
                                            out = old_12.at(1);
                                            self.external.c.memory.set(old_12, self.external.c.memory.get(old_11));
                                            op = op.wrapping_sub(1);
                                            if op == 0 {
                                                break;
                                            }
                                        }
                                        from = window;
                                        if wnext < len {
                                            op = wnext;
                                            len = len.wrapping_sub(op);
                                            loop {
                                                let old_13 = from;
                                                from = old_13.at(1);
                                                let old_14 = out;
                                                out = old_14.at(1);
                                                self.external.c.memory.set(old_14, self.external.c.memory.get(old_13));
                                                op = op.wrapping_sub(1);
                                                if op == 0 {
                                                    break;
                                                }
                                            }
                                            from = out.at(-(dist as i64));
                                        }
                                    }
                                } else {
                                    from = from.at(wnext.wrapping_sub(op));
                                    if op < len {
                                        len = len.wrapping_sub(op);
                                        loop {
                                            let old_15 = from;
                                            from = old_15.at(1);
                                            let old_16 = out;
                                            out = old_16.at(1);
                                            self.external.c.memory.set(old_16, self.external.c.memory.get(old_15));
                                            op = op.wrapping_sub(1);
                                            if op == 0 {
                                                break;
                                            }
                                        }
                                        from = out.at(-(dist as i64));
                                    }
                                }
                                while len > 2 {
                                    let old_17 = from;
                                    from = old_17.at(1);
                                    let old_18 = out;
                                    out = old_18.at(1);
                                    self.external.c.memory.set(old_18, self.external.c.memory.get(old_17));
                                    let old_19 = from;
                                    from = old_19.at(1);
                                    let old_20 = out;
                                    out = old_20.at(1);
                                    self.external.c.memory.set(old_20, self.external.c.memory.get(old_19));
                                    let old_21 = from;
                                    from = old_21.at(1);
                                    let old_22 = out;
                                    out = old_22.at(1);
                                    self.external.c.memory.set(old_22, self.external.c.memory.get(old_21));
                                    len = len.wrapping_sub(3);
                                }
                                if len != 0 {
                                    let old_23 = from;
                                    from = old_23.at(1);
                                    let old_24 = out;
                                    out = old_24.at(1);
                                    self.external.c.memory.set(old_24, self.external.c.memory.get(old_23));
                                    if len > 1 {
                                        let old_25 = from;
                                        from = old_25.at(1);
                                        let old_26 = out;
                                        out = old_26.at(1);
                                        self.external.c.memory.set(old_26, self.external.c.memory.get(old_25));
                                    }
                                }
                            } else {
                                from = out.at(-(dist as i64));
                                loop {
                                    let old_27 = from;
                                    from = old_27.at(1);
                                    let old_28 = out;
                                    out = old_28.at(1);
                                    self.external.c.memory.set(old_28, self.external.c.memory.get(old_27));
                                    let old_29 = from;
                                    from = old_29.at(1);
                                    let old_30 = out;
                                    out = old_30.at(1);
                                    self.external.c.memory.set(old_30, self.external.c.memory.get(old_29));
                                    let old_31 = from;
                                    from = old_31.at(1);
                                    let old_32 = out;
                                    out = old_32.at(1);
                                    self.external.c.memory.set(old_32, self.external.c.memory.get(old_31));
                                    len = len.wrapping_sub(3);
                                    if !(len > 2) {
                                        break;
                                    }
                                }
                                if len != 0 {
                                    let old_33 = from;
                                    from = old_33.at(1);
                                    let old_34 = out;
                                    out = old_34.at(1);
                                    self.external.c.memory.set(old_34, self.external.c.memory.get(old_33));
                                    if len > 1 {
                                        let old_35 = from;
                                        from = old_35.at(1);
                                        let old_36 = out;
                                        out = old_36.at(1);
                                        self.external.c.memory.set(old_36, self.external.c.memory.get(old_35));
                                    }
                                }
                            }
                        } else if op & 64 == 0 {
                            here = dcode.at(self.external.c.memory.get(here.val()) as i32).at(hold & (1_u32 << op).wrapping_sub(1) as u64);
                            continue 'dodist;
                        } else {
                            self.external.c.memory.set(strm.msg(), c!(b"invalid distance code"));
                            self.external.c.memory.set(state.mode(), 16209);
                            break 'repeat;
                        }
                        break 'dodist;
                    }
                } else if op & 64 == 0 {
                    here = lcode.at(self.external.c.memory.get(here.val()) as i32).at(hold & (1_u32 << op).wrapping_sub(1) as u64);
                    continue 'dolen;
                } else if op & 32 != 0 {
                    self.external.c.memory.set(state.mode(), 16191);
                    break 'repeat;
                } else {
                    self.external.c.memory.set(strm.msg(), c!(b"invalid literal/length code"));
                    self.external.c.memory.set(state.mode(), 16209);
                    break 'repeat;
                }
                break 'dolen;
            }
            if !(in_ < last && out < end) {
                break;
            }
        }
        len = bits >> 3;
        in_ = in_.at(-(len as i64));
        bits = bits.wrapping_sub(len << 3);
        hold &= (1_u32 << bits).wrapping_sub(1) as u64;
        self.external.c.memory.set(strm.next_in(), in_);
        self.external.c.memory.set(strm.next_out(), out);
        self.external.c.memory.set(strm.avail_in(), (if in_ < last { 5 + last.since(in_) } else { 5 - in_.since(last) }) as u32);
        self.external.c.memory.set(strm.avail_out(), (if out < end { 257 + end.since(out) } else { 257 - out.since(end) }) as u32);
        self.external.c.memory.set(state.hold(), hold);
        self.external.c.memory.set(state.bits(), bits);
    }
}
