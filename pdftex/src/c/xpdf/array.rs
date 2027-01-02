//! From `Array`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Array_get(&mut self, this: Ptr<Array>, i: i32, obj: Ptr<Object>, recursion: i32) -> Ptr<Object> {
        if i < 0 || i >= self.external.c.memory.get(this.length()) {
            return self.Object_initNull(obj);
        }
        self.Object_fetch(self.external.c.memory.get(this.elems()).at(i), self.external.c.memory.get(this.xref()), obj, recursion)
    }

    pub(crate) fn Array_getNF(&mut self, this: Ptr<Array>, i: i32, obj: Ptr<Object>) -> Ptr<Object> {
        if i < 0 || i >= self.external.c.memory.get(this.length()) {
            return self.Object_initNull(obj);
        }
        self.Object_copy(self.external.c.memory.get(this.elems()).at(i), obj)
    }

    pub(crate) fn Array_drop(&mut self, this: Ptr<Array>) {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.length()) {
            self.Object_free(self.external.c.memory.get(this.elems()).at(i));
            i += 1;
        }
        self.gfree(self.external.c.memory.get(this.elems()).cast::<Void>());
    }

    pub(crate) fn Array_new(&mut self, xrefA: Ptr<XRef>) -> Ptr<Array> {
        let made: Ptr<Array> = self.external.c.memory.malloc(32).cast::<Array>();
        self.Array_init(made, xrefA);
        made
    }

    pub(crate) fn Array_add(&mut self, this: Ptr<Array>, elem: Ptr<Object>) {
        if self.external.c.memory.get(this.length()) == self.external.c.memory.get(this.size()) {
            if self.external.c.memory.get(this.length()) == 0 {
                self.external.c.memory.set(this.size(), 8);
            } else {
                self.external.c.memory.set(this.size(), self.external.c.memory.get(this.size()) * 2);
            }
            let value = self.greallocn(self.external.c.memory.get(this.elems()).cast::<Void>(), self.external.c.memory.get(this.size()), 16).cast::<Object>();
            self.external.c.memory.set(this.elems(), value);
        }
        self.external.c.memory.copy(self.external.c.memory.get(this.elems()).at(self.external.c.memory.get(this.length())), elem);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + 1);
    }

    fn Array_init(&mut self, this: Ptr<Array>, xrefA: Ptr<XRef>) {
        self.external.c.memory.set(this.xref(), xrefA);
        self.external.c.memory.set(this.elems(), Ptr::null());
        self.external.c.memory.set(this.length(), 0);
        self.external.c.memory.set(this.size(), 0);
        self.external.c.memory.set(this.ref_(), 1);
    }
}
