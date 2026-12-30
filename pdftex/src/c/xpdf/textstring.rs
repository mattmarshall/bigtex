//! From `TextString`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn TextString_new_2(&mut self, s: Ptr<GString>) -> Ptr<TextString> {
        let made: Ptr<TextString> = self.external.c.memory.malloc(16).cast::<TextString>();
        self.TextString_init_2(made, s);
        made
    }

    pub(crate) fn TextString_drop(&mut self, this: Ptr<TextString>) {
        self.gfree(self.external.c.memory.get(this.u()).cast::<Void>());
    }

    fn TextString_init_2(&mut self, this: Ptr<TextString>, s: Ptr<GString>) {
        self.external.c.memory.set(this.u(), Ptr::null());
        self.external.c.memory.set(this.size(), 0);
        self.external.c.memory.set(this.len(), 0);
        self.TextString_append_2(this, s);
    }

    pub(crate) fn TextString_new(&mut self) -> Ptr<TextString> {
        let made: Ptr<TextString> = self.external.c.memory.malloc(16).cast::<TextString>();
        self.TextString_init(made);
        made
    }

    fn TextString_append_2(&mut self, this: Ptr<TextString>, s: Ptr<GString>) -> Ptr<TextString> {
        self.TextString_insert_3(this, self.external.c.memory.get(this.len()), s)
    }

    pub(crate) fn TextString_new_3(&mut self, s: Ptr<TextString>) -> Ptr<TextString> {
        let made: Ptr<TextString> = self.external.c.memory.malloc(16).cast::<TextString>();
        self.TextString_init_3(made, s);
        made
    }

    fn TextString_init(&mut self, this: Ptr<TextString>) {
        self.external.c.memory.set(this.u(), Ptr::null());
        self.external.c.memory.set(this.size(), 0);
        self.external.c.memory.set(this.len(), 0);
    }

    pub(crate) fn TextString_insert(&mut self, this: Ptr<TextString>, idx: i32, c: u32) -> Ptr<TextString> {
        if idx >= 0 && idx <= self.external.c.memory.get(this.len()) {
            self.TextString_expand(this, 1);
            if idx < self.external.c.memory.get(this.len()) {
                self.external.c.memory.memmove(self.external.c.memory.get(this.u()).at(idx).at(1).cast::<Void>(), self.external.c.memory.get(this.u()).at(idx).cast::<Void>(), ((self.external.c.memory.get(this.len()) - idx) as u64).wrapping_mul(4));
            }
            self.external.c.memory.set(self.external.c.memory.get(this.u()).at(idx), c);
            self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + 1);
        }
        this
    }

    pub(crate) fn TextString_insert_3(&mut self, this: Ptr<TextString>, mut idx: i32, s: Ptr<GString>) -> Ptr<TextString> {
        let frame = self.external.c.memory.enter();
        let uBuf = self.external.c.memory.local::<u32>(100);
        let i = self.external.c.memory.local::<i32>(1);
        let mut n: i32 = 0;
        if idx >= 0 && idx <= self.external.c.memory.get(this.len()) {
            if self.GString_getChar(s, 0) as i32 & 255 == 254 && self.GString_getChar(s, 1) as i32 & 255 == 255 {
                self.external.c.memory.set(i, 2);
                n = 0;
                while self.getUTF16BE(s, i, uBuf.at(n)) != 0 {
                    n += 1;
                    if n as u64 == 100 {
                        self.TextString_insert_2(this, idx, uBuf, n);
                        idx += n;
                        n = 0;
                    }
                }
                if n > 0 {
                    self.TextString_insert_2(this, idx, uBuf, n);
                }
            } else if self.GString_getChar(s, 0) as i32 & 255 == 255 && self.GString_getChar(s, 1) as i32 & 255 == 254 {
                self.external.c.memory.set(i, 2);
                n = 0;
                while self.getUTF16LE(s, i, uBuf.at(n)) != 0 {
                    n += 1;
                    if n as u64 == 100 {
                        self.TextString_insert_2(this, idx, uBuf, n);
                        idx += n;
                        n = 0;
                    }
                }
                if n > 0 {
                    self.TextString_insert_2(this, idx, uBuf, n);
                }
            } else if self.GString_getChar(s, 0) as i32 & 255 == 239 && self.GString_getChar(s, 1) as i32 & 255 == 187 && self.GString_getChar(s, 2) as i32 & 255 == 191 {
                self.external.c.memory.set(i, 3);
                n = 0;
                while self.getUTF8(s, i, uBuf.at(n)) != 0 {
                    n += 1;
                    if n as u64 == 100 {
                        self.TextString_insert_2(this, idx, uBuf, n);
                        idx += n;
                        n = 0;
                    }
                }
                if n > 0 {
                    self.TextString_insert_2(this, idx, uBuf, n);
                }
            } else {
                n = self.GString_getLength(s);
                self.TextString_expand(this, n);
                if idx < self.external.c.memory.get(this.len()) {
                    self.external.c.memory.memmove(self.external.c.memory.get(this.u()).at(idx).at(n).cast::<Void>(), self.external.c.memory.get(this.u()).at(idx).cast::<Void>(), ((self.external.c.memory.get(this.len()) - idx) as u64).wrapping_mul(4));
                }
                self.external.c.memory.set(i, 0);
                while self.external.c.memory.get(i) < n {
                    let value = self.GString_getChar(s, self.external.c.memory.get(i)) as i32 & 255;
                    self.external.c.memory.set(self.external.c.memory.get(this.u()).at(idx + self.external.c.memory.get(i)), self.external.c.memory.get(self.external.c.pdfDocEncoding.at(value)));
                    self.external.c.memory.set(i, self.external.c.memory.get(i) + 1);
                }
                self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + n);
            }
        }
        let result = this;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn TextString_toUTF8(&mut self, this: Ptr<TextString>) -> Ptr<GString> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(8);
        let s: Ptr<GString> = self.GString_new();
        let mut i: i32 = 0;
        while i < self.external.c.memory.get(this.len()) {
            let n: i32 = self.mapUTF8(self.external.c.memory.get(self.external.c.memory.get(this.u()).at(i)), buf, 8);
            self.GString_append_4(s, buf, n);
            i += 1;
        }
        let result = s;
        self.external.c.memory.leave(frame);
        result
    }

    fn TextString_init_3(&mut self, this: Ptr<TextString>, s: Ptr<TextString>) {
        let value = self.external.c.memory.get(s.len());
        self.external.c.memory.set(this.size(), value);
        self.external.c.memory.set(this.len(), value);
        if self.external.c.memory.get(this.len()) != 0 {
            let value_2 = self.gmallocn(self.external.c.memory.get(this.size()), 4).cast::<u32>();
            self.external.c.memory.set(this.u(), value_2);
            self.external.c.memory.memcpy(self.external.c.memory.get(this.u()).cast::<Void>(), self.external.c.memory.get(s.u()).cast::<Void>(), (self.external.c.memory.get(this.len()) as u64).wrapping_mul(4));
        } else {
            self.external.c.memory.set(this.u(), Ptr::null());
        }
    }

    fn TextString_expand(&mut self, this: Ptr<TextString>, delta: i32) {
        let mut newLen: i32 = 0;
        newLen = self.external.c.memory.get(this.len()) + delta;
        if delta > 2147483647 - self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(this.size(), -1);
        } else if newLen <= self.external.c.memory.get(this.size()) {
            return;
        } else if self.external.c.memory.get(this.size()) > 0 && self.external.c.memory.get(this.size()) <= 1073741823 && self.external.c.memory.get(this.size()) * 2 >= newLen {
            self.external.c.memory.set(this.size(), self.external.c.memory.get(this.size()) * 2);
        } else {
            self.external.c.memory.set(this.size(), newLen);
        }
        let value = self.greallocn(self.external.c.memory.get(this.u()).cast::<Void>(), self.external.c.memory.get(this.size()), 4).cast::<u32>();
        self.external.c.memory.set(this.u(), value);
    }

    fn TextString_insert_2(&mut self, this: Ptr<TextString>, idx: i32, u2: Ptr<u32>, n: i32) -> Ptr<TextString> {
        if idx >= 0 && idx <= self.external.c.memory.get(this.len()) {
            self.TextString_expand(this, n);
            if idx < self.external.c.memory.get(this.len()) {
                self.external.c.memory.memmove(self.external.c.memory.get(this.u()).at(idx).at(n).cast::<Void>(), self.external.c.memory.get(this.u()).at(idx).cast::<Void>(), ((self.external.c.memory.get(this.len()) - idx) as u64).wrapping_mul(4));
            }
            self.external.c.memory.memcpy(self.external.c.memory.get(this.u()).at(idx).cast::<Void>(), u2.cast::<Void>(), (n as u64).wrapping_mul(4));
            self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + n);
        }
        this
    }
}
