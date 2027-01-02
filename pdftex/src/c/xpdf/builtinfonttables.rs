//! From `BuiltinFontTables`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn freeBuiltinFontTables(&mut self) {
        let mut i: i32 = 0;
        i = 0;
        while i < 14 {
            self.BuiltinFontWidths_delete(self.external.c.memory.get(self.external.c.builtinFonts.at(i).widths()));
            i += 1;
        }
    }

    pub(crate) fn initBuiltinFontTables(&mut self) {
        let value = self.BuiltinFontWidths_new(self.external.c.courierWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.widths(), value);
        let value_2 = self.BuiltinFontWidths_new(self.external.c.courierBoldWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(1).widths(), value_2);
        let value_3 = self.BuiltinFontWidths_new(self.external.c.courierBoldObliqueWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(2).widths(), value_3);
        let value_4 = self.BuiltinFontWidths_new(self.external.c.courierObliqueWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(3).widths(), value_4);
        let value_5 = self.BuiltinFontWidths_new(self.external.c.helveticaWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(4).widths(), value_5);
        let value_6 = self.BuiltinFontWidths_new(self.external.c.helveticaBoldWidthsTab, 316);
        self.external.c.memory.set(self.external.c.builtinFonts.at(5).widths(), value_6);
        let value_7 = self.BuiltinFontWidths_new(self.external.c.helveticaBoldObliqueWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(6).widths(), value_7);
        let value_8 = self.BuiltinFontWidths_new(self.external.c.helveticaObliqueWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(7).widths(), value_8);
        let value_9 = self.BuiltinFontWidths_new(self.external.c.symbolWidthsTab, 190);
        self.external.c.memory.set(self.external.c.builtinFonts.at(8).widths(), value_9);
        let value_10 = self.BuiltinFontWidths_new(self.external.c.timesBoldWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(9).widths(), value_10);
        let value_11 = self.BuiltinFontWidths_new(self.external.c.timesBoldItalicWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(10).widths(), value_11);
        let value_12 = self.BuiltinFontWidths_new(self.external.c.timesItalicWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(11).widths(), value_12);
        let value_13 = self.BuiltinFontWidths_new(self.external.c.timesRomanWidthsTab, 315);
        self.external.c.memory.set(self.external.c.builtinFonts.at(12).widths(), value_13);
        let value_14 = self.BuiltinFontWidths_new(self.external.c.zapfDingbatsWidthsTab, 202);
        self.external.c.memory.set(self.external.c.builtinFonts.at(13).widths(), value_14);
    }
}
