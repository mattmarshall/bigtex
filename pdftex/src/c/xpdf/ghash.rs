//! From `GHash`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GHash_startIter(&mut self, this: Ptr<GHash>, iter: Ptr<Ptr<GHashIter>>) {
        let value = self.external.c.memory.malloc(16).cast::<GHashIter>();
        self.external.c.memory.set(iter, value);
        self.external.c.memory.set(self.external.c.memory.get(iter).h(), -1);
        self.external.c.memory.set(self.external.c.memory.get(iter).p(), Ptr::null());
    }

    pub(crate) fn GHash_getNext(&mut self, this: Ptr<GHash>, iter: Ptr<Ptr<GHashIter>>, key: Ptr<Ptr<GString>>, val: Ptr<Ptr<Void>>) -> i32 {
        if self.external.c.memory.get(iter).is_null() {
            return 0;
        }
        if !self.external.c.memory.get(self.external.c.memory.get(iter).p()).is_null() {
            self.external.c.memory.set(self.external.c.memory.get(iter).p(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(iter).p()).next()));
        }
        while self.external.c.memory.get(self.external.c.memory.get(iter).p()).is_null() {
            let place = self.external.c.memory.get(iter).h();
            self.external.c.memory.set(place, self.external.c.memory.get(place) + 1);
            if self.external.c.memory.get(place) == self.external.c.memory.get(this.size()) {
                self.external.c.memory.free(self.external.c.memory.get(iter).cast::<Void>());
                self.external.c.memory.set(iter, Ptr::null());
                return 0;
            }
            self.external.c.memory.set(self.external.c.memory.get(iter).p(), self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(self.external.c.memory.get(self.external.c.memory.get(iter).h()))));
        }
        self.external.c.memory.set(key, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(iter).p()).key()));
        self.external.c.memory.set(val, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(iter).p()).val().p()));
        1
    }

    pub(crate) fn GHash_new(&mut self, deleteKeysA: i32) -> Ptr<GHash> {
        let made: Ptr<GHash> = self.external.c.memory.malloc(24).cast::<GHash>();
        self.GHash_init(made, deleteKeysA);
        made
    }

    pub(crate) fn GHash_add(&mut self, this: Ptr<GHash>, key: Ptr<GString>, val: Ptr<Void>) {
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let mut h: i32 = 0;
        if self.external.c.memory.get(this.len()) >= self.external.c.memory.get(this.size()) {
            self.GHash_expand(this);
        }
        p = self.external.c.memory.malloc(24).cast::<GHashBucket>();
        self.external.c.memory.set(p.key(), key);
        self.external.c.memory.set(p.val().p(), val);
        h = self.GHash_hash(this, key);
        self.external.c.memory.set(p.next(), self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h)));
        self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), p);
        self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + 1);
    }

    pub(crate) fn GHash_drop(&mut self, this: Ptr<GHash>) {
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let mut h: i32 = 0;
        h = 0;
        while h < self.external.c.memory.get(this.size()) {
            while !self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h)).is_null() {
                p = self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h));
                self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), self.external.c.memory.get(p.next()));
                if self.external.c.memory.get(this.deleteKeys()) != 0 {
                    self.GString_delete(self.external.c.memory.get(p.key()));
                }
                self.external.c.memory.free(p.cast::<Void>());
            }
            h += 1;
        }
        self.gfree(self.external.c.memory.get(this.tab()).cast::<Void>());
    }

    fn GHash_init(&mut self, this: Ptr<GHash>, deleteKeysA: i32) {
        let mut h: i32 = 0;
        self.external.c.memory.set(this.deleteKeys(), deleteKeysA);
        self.external.c.memory.set(this.size(), 7);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 8).cast::<Ptr<GHashBucket>>();
        self.external.c.memory.set(this.tab(), value);
        h = 0;
        while h < self.external.c.memory.get(this.size()) {
            self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), Ptr::null());
            h += 1;
        }
        self.external.c.memory.set(this.len(), 0);
    }

    fn GHash_expand(&mut self, this: Ptr<GHash>) {
        let mut oldTab: Ptr<Ptr<GHashBucket>> = Ptr::null();
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let mut oldSize: i32 = 0;
        let mut h: i32 = 0;
        let mut i: i32 = 0;
        oldSize = self.external.c.memory.get(this.size());
        oldTab = self.external.c.memory.get(this.tab());
        self.external.c.memory.set(this.size(), 2 * self.external.c.memory.get(this.size()) + 1);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 8).cast::<Ptr<GHashBucket>>();
        self.external.c.memory.set(this.tab(), value);
        h = 0;
        while h < self.external.c.memory.get(this.size()) {
            self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), Ptr::null());
            h += 1;
        }
        i = 0;
        while i < oldSize {
            while !self.external.c.memory.get(oldTab.at(i)).is_null() {
                p = self.external.c.memory.get(oldTab.at(i));
                self.external.c.memory.set(oldTab.at(i), self.external.c.memory.get(self.external.c.memory.get(oldTab.at(i)).next()));
                h = self.GHash_hash(this, self.external.c.memory.get(p.key()));
                self.external.c.memory.set(p.next(), self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h)));
                self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), p);
            }
            i += 1;
        }
        self.gfree(oldTab.cast::<Void>());
    }

    fn GHash_hash(&mut self, this: Ptr<GHash>, key: Ptr<GString>) -> i32 {
        let mut p: Ptr<i8> = Ptr::null();
        let mut h: u32 = 0;
        let mut i: i32 = 0;
        h = 0;
        p = self.GString_getCString(key);
        i = 0;
        while i < self.GString_getLength(key) {
            h = 17_u32.wrapping_mul(h).wrapping_add((self.external.c.memory.get(p) as i32 & 255) as u32);
            p = p.at(1);
            i += 1;
        }
        (h % self.external.c.memory.get(this.size()) as u32) as i32
    }

    pub(crate) fn GHash_killIter(&mut self, this: Ptr<GHash>, iter: Ptr<Ptr<GHashIter>>) {
        self.external.c.memory.free(self.external.c.memory.get(iter).cast::<Void>());
        self.external.c.memory.set(iter, Ptr::null());
    }

    pub(crate) fn GHash_lookup(&mut self, this: Ptr<GHash>, key: Ptr<GString>) -> Ptr<Void> {
        let frame = self.external.c.memory.enter();
        let h = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<GHashBucket> = Ptr::null();
        p = self.GHash_find(this, key, h);
        if p.is_null() {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        let result_2 = self.external.c.memory.get(p.val().p());
        self.external.c.memory.leave(frame);
        result_2
    }

    fn GHash_find(&mut self, this: Ptr<GHash>, key: Ptr<GString>, h: Ptr<i32>) -> Ptr<GHashBucket> {
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let value = self.GHash_hash(this, key);
        self.external.c.memory.set(h, value);
        p = self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(self.external.c.memory.get(h)));
        while !p.is_null() {
            if self.GString_cmp(self.external.c.memory.get(p.key()), key) == 0 {
                return p;
            }
            p = self.external.c.memory.get(p.next());
        }
        Ptr::null()
    }

    pub(crate) fn GHash_lookupInt(&mut self, this: Ptr<GHash>, key: Ptr<GString>) -> i32 {
        let frame = self.external.c.memory.enter();
        let h = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<GHashBucket> = Ptr::null();
        p = self.GHash_find(this, key, h);
        if p.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        let result = self.external.c.memory.get(p.val().i());
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn GHash_replace_2(&mut self, this: Ptr<GHash>, key: Ptr<GString>, val: i32) {
        let frame = self.external.c.memory.enter();
        let h = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<GHashBucket> = Ptr::null();
        p = self.GHash_find(this, key, h);
        if !p.is_null() {
            self.external.c.memory.set(p.val().i(), val);
            if self.external.c.memory.get(this.deleteKeys()) != 0 {
                self.GString_delete(key);
            }
        } else {
            self.GHash_add_2(this, key, val);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn GHash_add_2(&mut self, this: Ptr<GHash>, key: Ptr<GString>, val: i32) {
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let mut h: i32 = 0;
        if self.external.c.memory.get(this.len()) >= self.external.c.memory.get(this.size()) {
            self.GHash_expand(this);
        }
        p = self.external.c.memory.malloc(24).cast::<GHashBucket>();
        self.external.c.memory.set(p.key(), key);
        self.external.c.memory.set(p.val().i(), val);
        h = self.GHash_hash(this, key);
        self.external.c.memory.set(p.next(), self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h)));
        self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), p);
        self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + 1);
    }

    pub(crate) fn GHash_removeInt_2(&mut self, this: Ptr<GHash>, key: Ptr<i8>) -> i32 {
        let frame = self.external.c.memory.enter();
        let h = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let mut q: Ptr<Ptr<GHashBucket>> = Ptr::null();
        let mut val: i32 = 0;
        p = self.GHash_find_2(this, key, h);
        if p.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        q = self.external.c.memory.get(this.tab()).at(self.external.c.memory.get(h));
        while self.external.c.memory.get(q) != p {
            q = self.external.c.memory.get(q).next();
        }
        self.external.c.memory.set(q, self.external.c.memory.get(p.next()));
        if self.external.c.memory.get(this.deleteKeys()) != 0 {
            self.GString_delete(self.external.c.memory.get(p.key()));
        }
        val = self.external.c.memory.get(p.val().i());
        self.external.c.memory.free(p.cast::<Void>());
        self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) - 1);
        let result = val;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn GHash_removeInt(&mut self, this: Ptr<GHash>, key: Ptr<GString>) -> i32 {
        let frame = self.external.c.memory.enter();
        let h = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let mut q: Ptr<Ptr<GHashBucket>> = Ptr::null();
        let mut val: i32 = 0;
        p = self.GHash_find(this, key, h);
        if p.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        q = self.external.c.memory.get(this.tab()).at(self.external.c.memory.get(h));
        while self.external.c.memory.get(q) != p {
            q = self.external.c.memory.get(q).next();
        }
        self.external.c.memory.set(q, self.external.c.memory.get(p.next()));
        if self.external.c.memory.get(this.deleteKeys()) != 0 {
            self.GString_delete(self.external.c.memory.get(p.key()));
        }
        val = self.external.c.memory.get(p.val().i());
        self.external.c.memory.free(p.cast::<Void>());
        self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) - 1);
        let result = val;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn GHash_lookup_2(&mut self, this: Ptr<GHash>, key: Ptr<i8>) -> Ptr<Void> {
        let frame = self.external.c.memory.enter();
        let h = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<GHashBucket> = Ptr::null();
        p = self.GHash_find_2(this, key, h);
        if p.is_null() {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        let result_2 = self.external.c.memory.get(p.val().p());
        self.external.c.memory.leave(frame);
        result_2
    }

    fn GHash_find_2(&mut self, this: Ptr<GHash>, key: Ptr<i8>, h: Ptr<i32>) -> Ptr<GHashBucket> {
        let mut p: Ptr<GHashBucket> = Ptr::null();
        let value = self.GHash_hash_2(this, key);
        self.external.c.memory.set(h, value);
        p = self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(self.external.c.memory.get(h)));
        while !p.is_null() {
            if self.GString_cmp_2(self.external.c.memory.get(p.key()), key) == 0 {
                return p;
            }
            p = self.external.c.memory.get(p.next());
        }
        Ptr::null()
    }

    fn GHash_hash_2(&mut self, this: Ptr<GHash>, key: Ptr<i8>) -> i32 {
        let mut p: Ptr<i8> = Ptr::null();
        let mut h: u32 = 0;
        h = 0;
        p = key;
        while self.external.c.memory.get(p) != 0 {
            h = 17_u32.wrapping_mul(h).wrapping_add((self.external.c.memory.get(p) as i32 & 255) as u32);
            p = p.at(1);
        }
        (h % self.external.c.memory.get(this.size()) as u32) as i32
    }
}
