//! From `zutil`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn zlibVersion(&mut self) -> Ptr<i8> {
        c!(b"1.2.13")
    }

    pub(crate) fn zcalloc(&mut self, opaque: Ptr<Void>, items: u32, size: u32) -> Ptr<Void> {
        self.external.c.memory.malloc(items.wrapping_mul(size) as u64)
    }

    pub(crate) fn zcfree(&mut self, opaque: Ptr<Void>, ptr: Ptr<Void>) {
        self.external.c.memory.free(ptr);
    }
}
