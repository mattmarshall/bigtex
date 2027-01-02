//! From `UnicodeMap`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn UnicodeMapCache_new(&mut self) -> Ptr<UnicodeMapCache> {
        let made: Ptr<UnicodeMapCache> = self.external.c.memory.malloc(32).cast::<UnicodeMapCache>();
        self.UnicodeMapCache_init(made);
        made
    }

    pub(crate) fn UnicodeMap_new(&mut self, encodingNameA: Ptr<i8>, unicodeOutA: i32, rangesA: Ptr<UnicodeMapRange>, lenA: i32) -> Ptr<UnicodeMap> {
        let made: Ptr<UnicodeMap> = self.external.c.memory.malloc(48).cast::<UnicodeMap>();
        self.UnicodeMap_init(made, encodingNameA, unicodeOutA, rangesA, lenA);
        made
    }

    pub(crate) fn UnicodeMap_new_2(&mut self, encodingNameA: Ptr<i8>, unicodeOutA: i32, funcA: Function) -> Ptr<UnicodeMap> {
        let made: Ptr<UnicodeMap> = self.external.c.memory.malloc(48).cast::<UnicodeMap>();
        self.UnicodeMap_init_2(made, encodingNameA, unicodeOutA, funcA);
        made
    }

    pub(crate) fn UnicodeMap_drop(&mut self, this: Ptr<UnicodeMap>) {
        self.GString_delete(self.external.c.memory.get(this.encodingName()));
        if self.external.c.memory.get(this.kind()) as i32 == 0 && !self.external.c.memory.get(this.either().ranges()).is_null() {
            self.gfree(self.external.c.memory.get(this.either().ranges()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.eMaps()).is_null() {
            self.gfree(self.external.c.memory.get(this.eMaps()).cast::<Void>());
        }
    }

    pub(crate) fn UnicodeMapCache_drop(&mut self, this: Ptr<UnicodeMapCache>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 4 {
            if !self.external.c.memory.get(this.cache().at(i)).is_null() {
                self.UnicodeMap_decRefCnt(self.external.c.memory.get(this.cache().at(i)));
            }
            i += 1;
        }
    }

    fn UnicodeMapCache_init(&mut self, this: Ptr<UnicodeMapCache>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 4 {
            self.external.c.memory.set(this.cache().at(i), Ptr::null());
            i += 1;
        }
    }

    fn UnicodeMap_init(&mut self, this: Ptr<UnicodeMap>, encodingNameA: Ptr<i8>, unicodeOutA: i32, rangesA: Ptr<UnicodeMapRange>, lenA: i32) {
        let value = self.GString_new_2(encodingNameA);
        self.external.c.memory.set(this.encodingName(), value);
        self.external.c.memory.set(this.unicodeOut(), unicodeOutA);
        self.external.c.memory.set(this.kind(), 1);
        self.external.c.memory.set(this.either().ranges(), rangesA);
        self.external.c.memory.set(this.len(), lenA);
        self.external.c.memory.set(this.eMaps(), Ptr::null());
        self.external.c.memory.set(this.eMapsLen(), 0);
        self.external.c.memory.set(this.refCnt(), 1);
    }

    fn UnicodeMap_init_2(&mut self, this: Ptr<UnicodeMap>, encodingNameA: Ptr<i8>, unicodeOutA: i32, funcA: Function) {
        let value = self.GString_new_2(encodingNameA);
        self.external.c.memory.set(this.encodingName(), value);
        self.external.c.memory.set(this.unicodeOut(), unicodeOutA);
        self.external.c.memory.set(this.kind(), 2);
        self.external.c.memory.set(this.either().func(), funcA);
        self.external.c.memory.set(this.eMaps(), Ptr::null());
        self.external.c.memory.set(this.eMapsLen(), 0);
        self.external.c.memory.set(this.refCnt(), 1);
    }

    fn UnicodeMap_decRefCnt(&mut self, this: Ptr<UnicodeMap>) {
        let mut done: i32 = 0;
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) - 1);
        done = i32::from(self.external.c.memory.get(this.refCnt()) == 0);
        if done != 0 {
            self.UnicodeMap_delete(this);
        }
    }
}
