//! From `BuiltinFont`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn BuiltinFontWidths_new(&mut self, widths: Ptr<BuiltinFontWidth>, sizeA: i32) -> Ptr<BuiltinFontWidths> {
        let made: Ptr<BuiltinFontWidths> = self.external.c.memory.malloc(16).cast::<BuiltinFontWidths>();
        self.BuiltinFontWidths_init(made, widths, sizeA);
        made
    }

    pub(crate) fn BuiltinFontWidths_drop(&mut self, this: Ptr<BuiltinFontWidths>) {
        self.gfree(self.external.c.memory.get(this.tab()).cast::<Void>());
    }

    fn BuiltinFontWidths_init(&mut self, this: Ptr<BuiltinFontWidths>, widths: Ptr<BuiltinFontWidth>, sizeA: i32) {
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        self.external.c.memory.set(this.size(), sizeA);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 8).cast::<Ptr<BuiltinFontWidth>>();
        self.external.c.memory.set(this.tab(), value);
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(i), Ptr::null());
            i += 1;
        }
        i = 0;
        while i < sizeA {
            h = self.BuiltinFontWidths_hash(this, self.external.c.memory.get(widths.at(i).name()));
            self.external.c.memory.set(widths.at(i).next(), self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h)));
            self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(h), widths.at(i));
            i += 1;
        }
    }

    fn BuiltinFontWidths_hash(&mut self, this: Ptr<BuiltinFontWidths>, name: Ptr<i8>) -> i32 {
        let mut p: Ptr<i8> = Ptr::null();
        let mut h: u32 = 0;
        h = 0;
        p = name;
        while self.external.c.memory.get(p) != 0 {
            h = 17_u32.wrapping_mul(h).wrapping_add((self.external.c.memory.get(p) as i32 & 255) as u32);
            p = p.at(1);
        }
        (h % self.external.c.memory.get(this.size()) as u32) as i32
    }

    pub(crate) fn BuiltinFontWidths_getWidth(&mut self, this: Ptr<BuiltinFontWidths>, name: Ptr<i8>, width: Ptr<u16>) -> i32 {
        let mut h: i32 = 0;
        let mut p: Ptr<BuiltinFontWidth> = Ptr::null();
        h = self.BuiltinFontWidths_hash(this, name);
        p = self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(h));
        while !p.is_null() {
            if self.external.c.memory.strcmp(self.external.c.memory.get(p.name()), name) == 0 {
                self.external.c.memory.set(width, self.external.c.memory.get(p.width()));
                return 1;
            }
            p = self.external.c.memory.get(p.next());
        }
        self.external.c.memory.set(width, 0);
        0
    }
}
