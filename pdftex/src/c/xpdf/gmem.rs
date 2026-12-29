//! From `gmem`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn copyString(&mut self, s: Ptr<i8>) -> Ptr<i8> {
        let mut s1: Ptr<i8> = Ptr::null();
        let value = self.external.c.memory.strlen(s) as i32 + 1;
        s1 = self.gmalloc(value).cast::<i8>();
        self.external.c.memory.strcpy(s1, s);
        s1
    }

    pub(crate) fn gfree(&mut self, p: Ptr<Void>) {
        if !p.is_null() {
            self.external.c.memory.free(p);
        }
    }

    pub(crate) fn gMemError(&mut self, msg: Ptr<i8>) {
        self.external.c.memory.fprintf(STDERR, c!(b"%s\n"), &[msg.into()]);
        self.exit(1);
    }

    pub(crate) fn gmalloc(&mut self, size: i32) -> Ptr<Void> {
        let mut p: Ptr<Void> = Ptr::null();
        if size < 0 {
            self.gMemError(c!(b"Invalid memory allocation size"));
        }
        if size == 0 {
            return Ptr::null();
        }
        p = self.external.c.memory.malloc(size as u64);
        if p.is_null() {
            self.gMemError(c!(b"Out of memory"));
        }
        p
    }

    pub(crate) fn gmallocn(&mut self, nObjs: i32, objSize: i32) -> Ptr<Void> {
        let mut n: i32 = 0;
        if nObjs == 0 {
            return Ptr::null();
        }
        n = nObjs * objSize;
        if objSize <= 0 || nObjs < 0 || nObjs >= 2147483647 / objSize {
            self.gMemError(c!(b"Bogus memory allocation size"));
        }
        self.gmalloc(n)
    }

    pub(crate) fn greallocn(&mut self, p: Ptr<Void>, nObjs: i32, objSize: i32) -> Ptr<Void> {
        let mut n: i32 = 0;
        if nObjs == 0 {
            if !p.is_null() {
                self.gfree(p);
            }
            return Ptr::null();
        }
        n = nObjs * objSize;
        if objSize <= 0 || nObjs < 0 || nObjs >= 2147483647 / objSize {
            self.gMemError(c!(b"Bogus memory allocation size"));
        }
        self.grealloc(p, n)
    }

    pub(crate) fn grealloc(&mut self, p: Ptr<Void>, size: i32) -> Ptr<Void> {
        let mut q: Ptr<Void> = Ptr::null();
        if size < 0 {
            self.gMemError(c!(b"Invalid memory allocation size"));
        }
        if size == 0 {
            if !p.is_null() {
                self.external.c.memory.free(p);
            }
            return Ptr::null();
        }
        if !p.is_null() {
            q = self.external.c.memory.realloc(p, size as u64);
        } else {
            q = self.external.c.memory.malloc(size as u64);
        }
        if q.is_null() {
            self.gMemError(c!(b"Out of memory"));
        }
        q
    }
}
