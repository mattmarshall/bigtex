//! From `avlstuff`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn avl_xmalloc(&mut self, allocator: Ptr<LibavlAllocator>, size: u64) -> Ptr<Void> {
        assert!(!allocator.is_null() && size > 0);
        self.external.c.memory.xmalloc(size)
    }

    pub(crate) fn avl_xfree(&mut self, allocator: Ptr<LibavlAllocator>, mut block_: Ptr<Void>) {
        assert!(!allocator.is_null() && !block_.is_null());
        if !block_.is_null() {
            self.external.c.memory.free(block_);
        }
        block_ = Ptr::null();
    }

    pub(crate) fn comp_int_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        if self.external.c.memory.get(pa.cast::<i32>()) > self.external.c.memory.get(pb.cast::<i32>()) {
            return 1;
        }
        if self.external.c.memory.get(pa.cast::<i32>()) < self.external.c.memory.get(pb.cast::<i32>()) {
            return -1;
        }
        0
    }

    pub(crate) fn comp_string_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(pa.cast::<i8>(), pb.cast::<i8>())
    }

    pub(crate) fn compare_info(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, param: Ptr<Void>) -> i32 {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut as_: i32 = 0;
        let mut ae: i32 = 0;
        let mut bs: i32 = 0;
        let mut be: i32 = 0;
        let mut al: i32 = 0;
        let mut bl: i32 = 0;
        a = self.external.c.memory.get(pa.cast::<Oentry>().int0());
        b = self.external.c.memory.get(pb.cast::<Oentry>().int0());
        if a < 0 && b < 0 {
            as_ = i32::from(self.strings.str_start[-a as usize]);
            ae = i32::from(self.strings.str_start[(-a + 1) as usize]);
            bs = i32::from(self.strings.str_start[-b as usize]);
            be = i32::from(self.strings.str_start[(-b + 1) as usize]);
            al = ae - as_;
            bl = be - bs;
            if al < bl {
                return -1;
            }
            if al > bl {
                return 1;
            }
            while as_ < ae {
                if (self.strings.str_pool[as_ as usize] as i32) < self.strings.str_pool[bs as usize] as i32 {
                    return -1;
                }
                if self.strings.str_pool[as_ as usize] as i32 > self.strings.str_pool[bs as usize] as i32 {
                    return 1;
                }
                as_ += 1;
                bs += 1;
            }
        } else {
            if a < b {
                return -1;
            }
            if a > b {
                return 1;
            }
        }
        0
    }

    pub(crate) fn avlputobj(&mut self, objptr: i32, t: i32) {
        if self.external.c.memory.get(self.external.c.PdfObjTree.at(t)).is_null() {
            let value = self.avl_create(COMPARE_INFO, Ptr::null(), self.external.c.avl_xallocator);
            self.external.c.memory.set(self.external.c.PdfObjTree.at(t), value);
            if self.external.c.memory.get(self.external.c.PdfObjTree.at(t)).is_null() {
                self.pdftex_fail(c!(b"avlstuff.c: avl_create() PdfObjTree failed"), &[]);
            }
        }
        self.external.c.avlputobj_oe = self.external.c.memory.xmalloc(8).cast::<Oentry>();
        self.external.c.memory.set(self.external.c.avlputobj_oe.int0(), self.pdf_objects.obj_tab[objptr as usize].int0);
        self.external.c.memory.set(self.external.c.avlputobj_oe.objptr(), objptr);
        self.external.c.avlputobj_pp = self.avl_probe(self.external.c.memory.get(self.external.c.PdfObjTree.at(t)), self.external.c.avlputobj_oe.cast::<Void>());
        if self.external.c.avlputobj_pp.is_null() {
            self.pdftex_fail(c!(b"avlstuff.c: avl_probe() out of memory in insertion"), &[]);
        }
    }

    pub(crate) fn avlfindobj(&mut self, t: i32, i: i32, byname: i32) -> i32 {
        if byname > 0 {
            self.external.c.memory.set(self.external.c.avlfindobj_tmp.int0(), -i);
        } else {
            self.external.c.memory.set(self.external.c.avlfindobj_tmp.int0(), i);
        }
        if self.external.c.memory.get(self.external.c.PdfObjTree.at(t)).is_null() {
            return 0;
        }
        self.external.c.avlfindobj_p = self.avl_find(self.external.c.memory.get(self.external.c.PdfObjTree.at(t)), self.external.c.avlfindobj_tmp.cast::<Void>()).cast::<Oentry>();
        if self.external.c.avlfindobj_p.is_null() {
            return 0;
        }
        self.external.c.memory.get(self.external.c.avlfindobj_p.objptr())
    }
}
