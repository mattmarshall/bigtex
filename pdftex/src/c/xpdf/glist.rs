//! From `GList`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GList_new(&mut self) -> Ptr<GList> {
        let made: Ptr<GList> = self.external.c.memory.malloc(24).cast::<GList>();
        self.GList_init(made);
        made
    }

    pub(crate) fn GList_drop(&mut self, this: Ptr<GList>) {
        self.gfree(self.external.c.memory.get(this.data()).cast::<Void>());
    }

    fn GList_init(&mut self, this: Ptr<GList>) {
        self.external.c.memory.set(this.size(), 8);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 8).cast::<Ptr<Void>>();
        self.external.c.memory.set(this.data(), value);
        self.external.c.memory.set(this.length(), 0);
        self.external.c.memory.set(this.inc(), 0);
    }

    pub(crate) fn GList_append(&mut self, this: Ptr<GList>, p: Ptr<Void>) {
        if self.external.c.memory.get(this.length()) >= self.external.c.memory.get(this.size()) {
            self.GList_expand(this);
        }
        let old = self.external.c.memory.get(this.length());
        self.external.c.memory.set(this.length(), old + 1);
        self.external.c.memory.set(self.external.c.memory.get(this.data()).at(old), p);
    }

    fn GList_expand(&mut self, this: Ptr<GList>) {
        self.external.c.memory.set(this.size(), self.external.c.memory.get(this.size()) + self.external.c.memory.get(if self.external.c.memory.get(this.inc()) > 0 { this.inc() } else { this.size() }));
        let value = self.greallocn(self.external.c.memory.get(this.data()).cast::<Void>(), self.external.c.memory.get(this.size()), 8).cast::<Ptr<Void>>();
        self.external.c.memory.set(this.data(), value);
    }

    pub(crate) fn GList_append_2(&mut self, this: Ptr<GList>, list: Ptr<GList>) {
        let mut i: i32 = 0;
        while self.external.c.memory.get(this.length()) + self.external.c.memory.get(list.length()) > self.external.c.memory.get(this.size()) {
            self.GList_expand(this);
        }
        i = 0;
        while i < self.external.c.memory.get(list.length()) {
            let old = self.external.c.memory.get(this.length());
            self.external.c.memory.set(this.length(), old + 1);
            self.external.c.memory.set(self.external.c.memory.get(this.data()).at(old), self.external.c.memory.get(self.external.c.memory.get(list.data()).at(i)));
            i += 1;
        }
    }

    pub(crate) fn GList_del(&mut self, this: Ptr<GList>, i: i32) -> Ptr<Void> {
        let mut p: Ptr<Void> = Ptr::null();
        p = self.external.c.memory.get(self.external.c.memory.get(this.data()).at(i));
        if i < self.external.c.memory.get(this.length()) - 1 {
            self.external.c.memory.memmove(self.external.c.memory.get(this.data()).at(i).cast::<Void>(), self.external.c.memory.get(this.data()).at(i).at(1).cast::<Void>(), ((self.external.c.memory.get(this.length()) - i - 1) as u64).wrapping_mul(8));
        }
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) - 1);
        if self.external.c.memory.get(this.size()) - self.external.c.memory.get(this.length()) >= (if self.external.c.memory.get(this.inc()) > 0 { self.external.c.memory.get(this.inc()) } else { self.external.c.memory.get(this.size()) / 2 }) {
            self.GList_shrink(this);
        }
        p
    }

    fn GList_shrink(&mut self, this: Ptr<GList>) {
        self.external.c.memory.set(this.size(), self.external.c.memory.get(this.size()) - (if self.external.c.memory.get(this.inc()) > 0 { self.external.c.memory.get(this.inc()) } else { self.external.c.memory.get(this.size()) / 2 }));
        let value = self.greallocn(self.external.c.memory.get(this.data()).cast::<Void>(), self.external.c.memory.get(this.size()), 8).cast::<Ptr<Void>>();
        self.external.c.memory.set(this.data(), value);
    }
}
