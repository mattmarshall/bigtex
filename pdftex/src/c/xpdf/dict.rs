//! From `Dict`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Dict_lookupNF(&mut self, this: Ptr<Dict>, key: Ptr<i8>, obj: Ptr<Object>) -> Ptr<Object> {
        let mut e: Ptr<DictEntry> = Ptr::null();
        e = self.Dict_find(this, key);
        if !e.is_null() { self.Object_copy(e.val(), obj) } else { self.Object_initNull(obj) }
    }

    pub(crate) fn Dict_lookup(&mut self, this: Ptr<Dict>, key: Ptr<i8>, obj: Ptr<Object>, recursion: i32) -> Ptr<Object> {
        let mut e: Ptr<DictEntry> = Ptr::null();
        e = self.Dict_find(this, key);
        if !e.is_null() { self.Object_fetch(e.val(), self.external.c.memory.get(this.xref()), obj, recursion) } else { self.Object_initNull(obj) }
    }

    fn Dict_find(&mut self, this: Ptr<Dict>, key: Ptr<i8>) -> Ptr<DictEntry> {
        let mut e: Ptr<DictEntry> = Ptr::null();
        let mut h: i32 = 0;
        h = self.Dict_hash(this, key);
        e = self.external.c.memory.get(self.external.c.memory.get(this.hashTab()).at(h));
        while !e.is_null() {
            if self.external.c.memory.strcmp(key, self.external.c.memory.get(e.key())) == 0 {
                return e;
            }
            e = self.external.c.memory.get(e.next());
        }
        Ptr::null()
    }

    pub(crate) fn Dict_getKey(&mut self, this: Ptr<Dict>, i: i32) -> Ptr<i8> {
        self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(i).key())
    }

    pub(crate) fn Dict_getValNF(&mut self, this: Ptr<Dict>, i: i32, obj: Ptr<Object>) -> Ptr<Object> {
        self.Object_copy(self.external.c.memory.get(this.entries()).at(i).val(), obj)
    }

    pub(crate) fn Dict_getVal(&mut self, this: Ptr<Dict>, i: i32, obj: Ptr<Object>) -> Ptr<Object> {
        self.Object_fetch(self.external.c.memory.get(this.entries()).at(i).val(), self.external.c.memory.get(this.xref()), obj, 0)
    }

    fn Dict_hash(&mut self, this: Ptr<Dict>, key: Ptr<i8>) -> i32 {
        let mut p: Ptr<i8> = Ptr::null();
        let mut h: u32 = 0;
        h = 0;
        p = key;
        while self.external.c.memory.get(p) != 0 {
            h = 17_u32.wrapping_mul(h).wrapping_add((self.external.c.memory.get(p) as i32 & 255) as u32);
            p = p.at(1);
        }
        (h % (2 * self.external.c.memory.get(this.size()) - 1) as u32) as i32
    }

    pub(crate) fn Dict_new(&mut self, xrefA: Ptr<XRef>) -> Ptr<Dict> {
        let made: Ptr<Dict> = self.external.c.memory.malloc(40).cast::<Dict>();
        self.Dict_init(made, xrefA);
        made
    }

    pub(crate) fn Dict_add(&mut self, this: Ptr<Dict>, key: Ptr<i8>, val: Ptr<Object>) {
        let mut e: Ptr<DictEntry> = Ptr::null();
        let mut h: i32 = 0;
        e = self.Dict_find(this, key);
        if !e.is_null() {
            self.Object_free(e.val());
            self.external.c.memory.copy(e.val(), val);
            self.gfree(key.cast::<Void>());
        } else {
            if self.external.c.memory.get(this.length()) == self.external.c.memory.get(this.size()) {
                self.Dict_expand(this);
            }
            h = self.Dict_hash(this, key);
            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(self.external.c.memory.get(this.length())).key(), key);
            self.external.c.memory.copy(self.external.c.memory.get(this.entries()).at(self.external.c.memory.get(this.length())).val(), val);
            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(self.external.c.memory.get(this.length())).next(), self.external.c.memory.get(self.external.c.memory.get(this.hashTab()).at(h)));
            self.external.c.memory.set(self.external.c.memory.get(this.hashTab()).at(h), self.external.c.memory.get(this.entries()).at(self.external.c.memory.get(this.length())));
            self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + 1);
        }
    }

    pub(crate) fn Dict_drop(&mut self, this: Ptr<Dict>) {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.length()) {
            self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(i).key()).cast::<Void>());
            self.Object_free(self.external.c.memory.get(this.entries()).at(i).val());
            i += 1;
        }
        self.gfree(self.external.c.memory.get(this.entries()).cast::<Void>());
        self.gfree(self.external.c.memory.get(this.hashTab()).cast::<Void>());
    }

    fn Dict_init(&mut self, this: Ptr<Dict>, xrefA: Ptr<XRef>) {
        self.external.c.memory.set(this.xref(), xrefA);
        self.external.c.memory.set(this.size(), 8);
        self.external.c.memory.set(this.length(), 0);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 32).cast::<DictEntry>();
        self.external.c.memory.set(this.entries(), value);
        let value_2 = self.gmallocn(2 * self.external.c.memory.get(this.size()) - 1, 8).cast::<Ptr<DictEntry>>();
        self.external.c.memory.set(this.hashTab(), value_2);
        self.external.c.memory.memset(self.external.c.memory.get(this.hashTab()).cast::<Void>(), 0, ((2 * self.external.c.memory.get(this.size()) - 1) as u64).wrapping_mul(8));
        self.external.c.memory.set(this.ref_(), 1);
    }

    fn Dict_expand(&mut self, this: Ptr<Dict>) {
        let mut h: i32 = 0;
        let mut i: i32 = 0;
        self.external.c.memory.set(this.size(), self.external.c.memory.get(this.size()) * 2);
        let value = self.greallocn(self.external.c.memory.get(this.entries()).cast::<Void>(), self.external.c.memory.get(this.size()), 32).cast::<DictEntry>();
        self.external.c.memory.set(this.entries(), value);
        let value_2 = self.greallocn(self.external.c.memory.get(this.hashTab()).cast::<Void>(), 2 * self.external.c.memory.get(this.size()) - 1, 8).cast::<Ptr<DictEntry>>();
        self.external.c.memory.set(this.hashTab(), value_2);
        self.external.c.memory.memset(self.external.c.memory.get(this.hashTab()).cast::<Void>(), 0, ((2 * self.external.c.memory.get(this.size()) - 1) as u64).wrapping_mul(8));
        i = 0;
        while i < self.external.c.memory.get(this.length()) {
            h = self.Dict_hash(this, self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(i).key()));
            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).next(), self.external.c.memory.get(self.external.c.memory.get(this.hashTab()).at(h)));
            self.external.c.memory.set(self.external.c.memory.get(this.hashTab()).at(h), self.external.c.memory.get(this.entries()).at(i));
            i += 1;
        }
    }
}
