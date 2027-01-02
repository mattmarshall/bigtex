//! From `UnicodeRemapping`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn UnicodeRemapping_new(&mut self) -> Ptr<UnicodeRemapping> {
        let made: Ptr<UnicodeRemapping> = self.external.c.memory.malloc(1040).cast::<UnicodeRemapping>();
        self.UnicodeRemapping_init(made);
        made
    }

    pub(crate) fn UnicodeRemapping_drop(&mut self, this: Ptr<UnicodeRemapping>) {
        self.gfree(self.external.c.memory.get(this.sMap()).cast::<Void>());
    }

    fn UnicodeRemapping_init(&mut self, this: Ptr<UnicodeRemapping>) {
        let mut i: i32 = 0;
        while i < 256 {
            self.external.c.memory.set(this.page0().at(i), i as u32);
            i += 1;
        }
        self.external.c.memory.set(this.sMap(), Ptr::null());
        self.external.c.memory.set(this.sMapSize(), 0);
        self.external.c.memory.set(this.sMapLen(), 0);
    }
}
