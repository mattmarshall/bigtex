//! From `NameToCharCode`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn NameToCharCode_new(&mut self) -> Ptr<NameToCharCode> {
        let made: Ptr<NameToCharCode> = self.external.c.memory.malloc(16).cast::<NameToCharCode>();
        self.NameToCharCode_init(made);
        made
    }

    pub(crate) fn NameToCharCode_add(&mut self, this: Ptr<NameToCharCode>, name: Ptr<i8>, c: u32) {
        let mut oldTab: Ptr<NameToCharCodeEntry> = Ptr::null();
        let mut h: i32 = 0;
        let mut i: i32 = 0;
        let mut oldSize: i32 = 0;
        if self.external.c.memory.get(this.len()) >= self.external.c.memory.get(this.size()) / 2 {
            oldSize = self.external.c.memory.get(this.size());
            oldTab = self.external.c.memory.get(this.tab());
            self.external.c.memory.set(this.size(), 2 * self.external.c.memory.get(this.size()) + 1);
            let value = self.gmallocn(self.external.c.memory.get(this.size()), 16).cast::<NameToCharCodeEntry>();
            self.external.c.memory.set(this.tab(), value);
            h = 0;
            while h < self.external.c.memory.get(this.size()) {
                self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h).name(), Ptr::null());
                h += 1;
            }
            i = 0;
            while i < oldSize {
                if !self.external.c.memory.get(oldTab.at(i).name()).is_null() {
                    h = self.NameToCharCode_hash(this, self.external.c.memory.get(oldTab.at(i).name()));
                    while !self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).name()).is_null() {
                        h += 1;
                        if h == self.external.c.memory.get(this.size()) {
                            h = 0;
                        }
                    }
                    self.external.c.memory.copy(self.external.c.memory.get(this.tab()).at(h), oldTab.at(i));
                }
                i += 1;
            }
            self.gfree(oldTab.cast::<Void>());
        }
        h = self.NameToCharCode_hash(this, name);
        while !self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).name()).is_null() && self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).name()), name) != 0 {
            h += 1;
            if h == self.external.c.memory.get(this.size()) {
                h = 0;
            }
        }
        if self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).name()).is_null() {
            let value_2 = self.copyString(name);
            self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h).name(), value_2);
        }
        self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h).c(), c);
        self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + 1);
    }

    pub(crate) fn NameToCharCode_drop(&mut self, this: Ptr<NameToCharCode>) {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            if !self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(i).name()).is_null() {
                self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(i).name()).cast::<Void>());
            }
            i += 1;
        }
        self.gfree(self.external.c.memory.get(this.tab()).cast::<Void>());
    }

    fn NameToCharCode_init(&mut self, this: Ptr<NameToCharCode>) {
        let mut i: i32 = 0;
        self.external.c.memory.set(this.size(), 31);
        self.external.c.memory.set(this.len(), 0);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 16).cast::<NameToCharCodeEntry>();
        self.external.c.memory.set(this.tab(), value);
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(i).name(), Ptr::null());
            i += 1;
        }
    }

    fn NameToCharCode_hash(&mut self, this: Ptr<NameToCharCode>, name: Ptr<i8>) -> i32 {
        let mut p: Ptr<i8> = Ptr::null();
        let mut h: u32 = 0;
        h = 0;
        p = name;
        while self.external.c.memory.get(p) != 0 {
            h = 17_u32.wrapping_mul(h).wrapping_add((self.external.c.memory.get(p) as i32 & 255) as u32);
            p = p.at(1);
        }
        (h % self.external.c.memory.get(this.size()) as u32) as i32
    }

    pub(crate) fn NameToCharCode_lookup(&mut self, this: Ptr<NameToCharCode>, name: Ptr<i8>) -> u32 {
        let mut h: i32 = 0;
        h = self.NameToCharCode_hash(this, name);
        while !self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).name()).is_null() {
            if self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).name()), name) == 0 {
                return self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h).c());
            }
            h += 1;
            if h == self.external.c.memory.get(this.size()) {
                h = 0;
            }
        }
        0
    }
}
