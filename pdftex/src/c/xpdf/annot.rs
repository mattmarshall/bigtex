//! From `Annot`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn BuiltinFontWidths_delete(&mut self, object: Ptr<BuiltinFontWidths>) {
        if !object.is_null() {
            self.BuiltinFontWidths_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }
}
