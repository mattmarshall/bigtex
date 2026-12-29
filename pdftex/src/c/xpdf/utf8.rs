//! From `UTF8`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn mapUTF8(&mut self, u: u32, buf: Ptr<i8>, bufSize: i32) -> i32 {
        if u <= 127 {
            if bufSize < 1 {
                return 0;
            }
            self.external.c.memory.set(buf, u as i8);
            return 1;
        } else if u <= 2047 {
            if bufSize < 2 {
                return 0;
            }
            self.external.c.memory.set(buf, 192_u32.wrapping_add(u >> 6) as i8);
            self.external.c.memory.set(buf.at(1), 128_u32.wrapping_add(u & 63) as i8);
            return 2;
        } else if u <= 65535 {
            if bufSize < 3 {
                return 0;
            }
            self.external.c.memory.set(buf, 224_u32.wrapping_add(u >> 12) as i8);
            self.external.c.memory.set(buf.at(1), 128_u32.wrapping_add(u >> 6 & 63) as i8);
            self.external.c.memory.set(buf.at(2), 128_u32.wrapping_add(u & 63) as i8);
            return 3;
        } else if u <= 1114111 {
            if bufSize < 4 {
                return 0;
            }
            self.external.c.memory.set(buf, 240_u32.wrapping_add(u >> 18) as i8);
            self.external.c.memory.set(buf.at(1), 128_u32.wrapping_add(u >> 12 & 63) as i8);
            self.external.c.memory.set(buf.at(2), 128_u32.wrapping_add(u >> 6 & 63) as i8);
            self.external.c.memory.set(buf.at(3), 128_u32.wrapping_add(u & 63) as i8);
            return 4;
        } else {
            return 0;
        }
    }

    fn mapUCS2(&mut self, u: u32, buf: Ptr<i8>, bufSize: i32) -> i32 {
        if u <= 65535 {
            if bufSize < 2 {
                return 0;
            }
            self.external.c.memory.set(buf, (u >> 8 & 255) as i8);
            self.external.c.memory.set(buf.at(1), (u & 255) as i8);
            return 2;
        } else {
            return 0;
        }
    }

    pub(crate) fn getUTF16BE(&mut self, s: Ptr<GString>, i: Ptr<i32>, u: Ptr<u32>) -> i32 {
        let mut w0: i32 = 0;
        let mut w1: i32 = 0;
        if self.external.c.memory.get(i) >= self.GString_getLength(s) - 1 {
            return 0;
        }
        w0 = (self.GString_getChar(s, self.external.c.memory.get(i)) as i32 & 255) << 8 | self.GString_getChar(s, self.external.c.memory.get(i) + 1) as i32 & 255;
        self.external.c.memory.set(i, self.external.c.memory.get(i) + 2);
        if w0 < 55296 || w0 >= 57344 {
            self.external.c.memory.set(u, w0 as u32);
        } else if self.external.c.memory.get(i) < self.GString_getLength(s) - 1 {
            w1 = (self.GString_getChar(s, self.external.c.memory.get(i)) as i32 & 255) << 8 | self.GString_getChar(s, self.external.c.memory.get(i) + 1) as i32 & 255;
            self.external.c.memory.set(i, self.external.c.memory.get(i) + 2);
            self.external.c.memory.set(u, (65536 + (w0 - 55296 << 10) + (w1 - 56320)) as u32);
        } else {
            self.external.c.memory.set(u, w0 as u32);
        }
        1
    }

    pub(crate) fn getUTF16LE(&mut self, s: Ptr<GString>, i: Ptr<i32>, u: Ptr<u32>) -> i32 {
        let mut w0: i32 = 0;
        let mut w1: i32 = 0;
        if self.external.c.memory.get(i) >= self.GString_getLength(s) - 1 {
            return 0;
        }
        w0 = self.GString_getChar(s, self.external.c.memory.get(i)) as i32 & 255 | (self.GString_getChar(s, self.external.c.memory.get(i) + 1) as i32 & 255) << 8;
        self.external.c.memory.set(i, self.external.c.memory.get(i) + 2);
        if w0 < 55296 || w0 >= 57344 {
            self.external.c.memory.set(u, w0 as u32);
        } else if self.external.c.memory.get(i) < self.GString_getLength(s) - 1 {
            w1 = self.GString_getChar(s, self.external.c.memory.get(i)) as i32 & 255 | (self.GString_getChar(s, self.external.c.memory.get(i) + 1) as i32 & 255) << 8;
            self.external.c.memory.set(i, self.external.c.memory.get(i) + 2);
            self.external.c.memory.set(u, (65536 + (w0 - 55296 << 10) + (w1 - 56320)) as u32);
        } else {
            self.external.c.memory.set(u, w0 as u32);
        }
        1
    }

    pub(crate) fn getUTF8(&mut self, s: Ptr<GString>, i: Ptr<i32>, u: Ptr<u32>) -> i32 {
        let mut c0: u8 = 0;
        let mut c1: u8 = 0;
        let mut c2: u8 = 0;
        let mut c3: u8 = 0;
        let mut c4: u8 = 0;
        let mut c5: u8 = 0;
        if self.external.c.memory.get(i) >= self.GString_getLength(s) {
            return 0;
        }
        let old = self.external.c.memory.get(i);
        self.external.c.memory.set(i, old + 1);
        c0 = self.GString_getChar(s, old) as u8;
        if (c0 as i32) < 128 {
            self.external.c.memory.set(u, c0 as u32);
        } else if (c0 as i32) < 224 {
            if self.external.c.memory.get(i) < self.GString_getLength(s) && {
                c1 = self.GString_getChar(s, self.external.c.memory.get(i)) as u8;
                c1 as i32 & 192 == 128
            } {
                self.external.c.memory.set(i, self.external.c.memory.get(i) + 1);
                self.external.c.memory.set(u, ((c0 as i32 & 31) << 6 | c1 as i32 & 63) as u32);
            } else {
                self.external.c.memory.set(u, c0 as u32);
            }
        } else if (c0 as i32) < 240 {
            if self.external.c.memory.get(i) < self.GString_getLength(s) - 1 && {
                c1 = self.GString_getChar(s, self.external.c.memory.get(i)) as u8;
                c1 as i32 & 192 == 128
            } && {
                c2 = self.GString_getChar(s, self.external.c.memory.get(i) + 1) as u8;
                c2 as i32 & 192 == 128
            } {
                self.external.c.memory.set(i, self.external.c.memory.get(i) + 2);
                self.external.c.memory.set(u, ((c0 as i32 & 15) << 12 | (c1 as i32 & 63) << 6 | c2 as i32 & 63) as u32);
            } else {
                self.external.c.memory.set(u, c0 as u32);
            }
        } else if (c0 as i32) < 248 {
            if self.external.c.memory.get(i) < self.GString_getLength(s) - 2 && {
                c1 = self.GString_getChar(s, self.external.c.memory.get(i)) as u8;
                c1 as i32 & 192 == 128
            } && {
                c2 = self.GString_getChar(s, self.external.c.memory.get(i) + 1) as u8;
                c2 as i32 & 192 == 128
            } && {
                c3 = self.GString_getChar(s, self.external.c.memory.get(i) + 2) as u8;
                c3 as i32 & 192 == 128
            } {
                self.external.c.memory.set(i, self.external.c.memory.get(i) + 3);
                self.external.c.memory.set(u, ((c0 as i32 & 7) << 18 | (c1 as i32 & 63) << 12 | (c2 as i32 & 63) << 6 | c3 as i32 & 63) as u32);
            } else {
                self.external.c.memory.set(u, c0 as u32);
            }
        } else if (c0 as i32) < 252 {
            if self.external.c.memory.get(i) < self.GString_getLength(s) - 3 && {
                c1 = self.GString_getChar(s, self.external.c.memory.get(i)) as u8;
                c1 as i32 & 192 == 128
            } && {
                c2 = self.GString_getChar(s, self.external.c.memory.get(i) + 1) as u8;
                c2 as i32 & 192 == 128
            } && {
                c3 = self.GString_getChar(s, self.external.c.memory.get(i) + 2) as u8;
                c3 as i32 & 192 == 128
            } && {
                c4 = self.GString_getChar(s, self.external.c.memory.get(i) + 3) as u8;
                c4 as i32 & 192 == 128
            } {
                self.external.c.memory.set(i, self.external.c.memory.get(i) + 4);
                self.external.c.memory.set(u, ((c0 as i32 & 3) << 24 | (c1 as i32 & 63) << 18 | (c2 as i32 & 63) << 12 | (c3 as i32 & 63) << 6 | c4 as i32 & 63) as u32);
            } else {
                self.external.c.memory.set(u, c0 as u32);
            }
        } else if (c0 as i32) < 254 {
            if self.external.c.memory.get(i) < self.GString_getLength(s) - 4 && {
                c1 = self.GString_getChar(s, self.external.c.memory.get(i)) as u8;
                c1 as i32 & 192 == 128
            } && {
                c2 = self.GString_getChar(s, self.external.c.memory.get(i) + 1) as u8;
                c2 as i32 & 192 == 128
            } && {
                c3 = self.GString_getChar(s, self.external.c.memory.get(i) + 2) as u8;
                c3 as i32 & 192 == 128
            } && {
                c4 = self.GString_getChar(s, self.external.c.memory.get(i) + 3) as u8;
                c4 as i32 & 192 == 128
            } && {
                c5 = self.GString_getChar(s, self.external.c.memory.get(i) + 4) as u8;
                c5 as i32 & 192 == 128
            } {
                self.external.c.memory.set(i, self.external.c.memory.get(i) + 5);
                self.external.c.memory.set(u, ((c0 as i32 & 1) << 30 | (c1 as i32 & 63) << 24 | (c2 as i32 & 63) << 18 | (c3 as i32 & 63) << 12 | (c4 as i32 & 63) << 6 | c5 as i32 & 63) as u32);
            } else {
                self.external.c.memory.set(u, c0 as u32);
            }
        } else {
            self.external.c.memory.set(u, c0 as u32);
        }
        1
    }
}
