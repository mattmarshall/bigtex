//! From `adler32`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn adler32_z(&mut self, mut adler: u64, mut buf: Ptr<u8>, mut len: u64) -> u64 {
        let mut sum2: u64 = 0;
        let mut n: u32 = 0;
        sum2 = adler >> 16 & 65535;
        adler &= 65535;
        if len == 1 {
            adler = adler.wrapping_add(self.external.c.memory.get(buf) as u64);
            if adler >= 65521 {
                adler = adler.wrapping_sub(65521);
            }
            sum2 = sum2.wrapping_add(adler);
            if sum2 >= 65521 {
                sum2 = sum2.wrapping_sub(65521);
            }
            return adler | sum2 << 16;
        }
        if buf.is_null() {
            return 1;
        }
        if len < 16 {
            while {
                let old = len;
                len = old.wrapping_sub(1);
                old != 0
            } {
                let old_2 = buf;
                buf = old_2.at(1);
                adler = adler.wrapping_add(self.external.c.memory.get(old_2) as u64);
                sum2 = sum2.wrapping_add(adler);
            }
            if adler >= 65521 {
                adler = adler.wrapping_sub(65521);
            }
            sum2 %= 65521;
            return adler | sum2 << 16;
        }
        while len >= 5552 {
            len = len.wrapping_sub(5552);
            n = 347;
            loop {
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(1)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(2)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(3)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(4)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(5)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(6)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(7)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(8)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(9)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(10)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(11)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(12)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(13)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(14)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(15)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                buf = buf.at(16);
                n = n.wrapping_sub(1);
                if n == 0 {
                    break;
                }
            }
            adler %= 65521;
            sum2 %= 65521;
        }
        if len != 0 {
            while len >= 16 {
                len = len.wrapping_sub(16);
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(1)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(2)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(3)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(4)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(5)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(6)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(7)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(8)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(9)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(10)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(11)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(12)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(13)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(14)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                {
                    adler = adler.wrapping_add(self.external.c.memory.get(buf.at(15)) as u64);
                    sum2 = sum2.wrapping_add(adler);
                }
                buf = buf.at(16);
            }
            while {
                let old_3 = len;
                len = old_3.wrapping_sub(1);
                old_3 != 0
            } {
                let old_4 = buf;
                buf = old_4.at(1);
                adler = adler.wrapping_add(self.external.c.memory.get(old_4) as u64);
                sum2 = sum2.wrapping_add(adler);
            }
            adler %= 65521;
            sum2 %= 65521;
        }
        adler | sum2 << 16
    }

    pub(crate) fn adler32(&mut self, adler: u64, buf: Ptr<u8>, len: u32) -> u64 {
        self.adler32_z(adler, buf, len as u64)
    }
}
