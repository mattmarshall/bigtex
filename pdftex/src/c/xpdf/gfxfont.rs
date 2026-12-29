//! From `GfxFont`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GfxFont_makeFont(&mut self, xref: Ptr<XRef>, tagA: Ptr<i8>, idA_from: Ptr<Ref>, fontDict: Ptr<Dict>) -> Ptr<GfxFont> {
        let frame = self.external.c.memory.enter();
        let idA = self.external.c.memory.local::<Ref>(1);
        let embFontIDA = self.external.c.memory.local::<Ref>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        self.external.c.memory.copy(idA, idA_from);
        let mut nameA: Ptr<GString> = Ptr::null();
        let mut typeA: u32 = 0;
        let mut font: Ptr<GfxFont> = Ptr::null();
        self.Object_init(obj1);
        nameA = Ptr::null();
        self.Dict_lookup(fontDict, c!(b"BaseFont"), obj1, 0);
        if self.Object_isName(obj1) != 0 {
            let value = self.Object_getName(obj1);
            nameA = self.GString_new_2(value);
        } else if self.Object_isString(obj1) != 0 {
            let value_2 = self.Object_getString(obj1);
            nameA = self.GString_copy(value_2);
        }
        self.Object_free(obj1);
        typeA = self.GfxFont_getFontType(xref, fontDict, embFontIDA);
        font = Ptr::null();
        if (typeA as i32) < 7 {
            font = self.Gfx8BitFont_new(xref, tagA, idA, nameA, typeA, embFontIDA, fontDict).cast::<GfxFont>();
        } else {
            font = self.GfxCIDFont_new(xref, tagA, idA, nameA, typeA, embFontIDA, fontDict).cast::<GfxFont>();
        }
        let result = font;
        self.external.c.memory.leave(frame);
        result
    }

    fn GfxFont_getFontType(&mut self, xref: Ptr<XRef>, fontDict: Ptr<Dict>, embID: Ptr<Ref>) -> u32 {
        let frame = self.external.c.memory.enter();
        let subtype = self.external.c.memory.local::<Object>(1);
        let fontDesc = self.external.c.memory.local::<Object>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let obj4 = self.external.c.memory.local::<Object>(1);
        let mut t: u32 = 0;
        let mut expectedType: u32 = 0;
        let mut fft: u32 = 0;
        let mut fontDict2: Ptr<Dict> = Ptr::null();
        self.Object_init(subtype);
        self.Object_init(fontDesc);
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        self.Object_init(obj4);
        let mut isType0: i32 = 0;
        let mut err: i32 = 0;
        t = 0;
        self.external.c.memory.set(embID.gen_(), -1);
        self.external.c.memory.set(embID.num(), -1);
        err = 0;
        self.Dict_lookup(fontDict, c!(b"Subtype"), subtype, 0);
        expectedType = 0;
        isType0 = 0;
        if self.Object_isName_2(subtype, c!(b"Type1")) != 0 || self.Object_isName_2(subtype, c!(b"MMType1")) != 0 {
            expectedType = 1;
        } else if self.Object_isName_2(subtype, c!(b"Type1C")) != 0 {
            expectedType = 2;
        } else if self.Object_isName_2(subtype, c!(b"Type3")) != 0 {
            expectedType = 4;
        } else if self.Object_isName_2(subtype, c!(b"TrueType")) != 0 {
            expectedType = 5;
        } else if self.Object_isName_2(subtype, c!(b"Type0")) != 0 {
            isType0 = 1;
        } else {
            let value = if self.Object_isName(subtype) != 0 { self.Object_getName(subtype) } else { c!(b"???") };
            self.c_error(0, -1, c!(b"Unknown font type: '{0:s}'"), &[value.into()]);
        }
        self.Object_free(subtype);
        fontDict2 = fontDict;
        let value_2 = self.Dict_lookup(fontDict, c!(b"DescendantFonts"), obj1, 0);
        if self.Object_isArray(value_2) != 0 {
            if self.Object_arrayGetLength(obj1) == 0 {
                self.c_error(0, -1, c!(b"Empty DescendantFonts array in font"), &[]);
                self.Object_initNull(obj2);
            } else {
                let value_3 = self.Object_arrayGet(obj1, 0, obj2, 0);
                if self.Object_isDict(value_3) != 0 {
                    if isType0 == 0 {
                        self.c_error(0, -1, c!(b"Non-CID font with DescendantFonts array"), &[]);
                    }
                    fontDict2 = self.Object_getDict(obj2);
                    self.Dict_lookup(fontDict2, c!(b"Subtype"), subtype, 0);
                    if self.Object_isName_2(subtype, c!(b"CIDFontType0")) != 0 {
                        if isType0 != 0 {
                            expectedType = 7;
                        }
                    } else if self.Object_isName_2(subtype, c!(b"CIDFontType2")) != 0 {
                        if isType0 != 0 {
                            expectedType = 10;
                        }
                    }
                    self.Object_free(subtype);
                }
            }
        } else {
            self.Object_initNull(obj2);
        }
        let value_4 = self.Dict_lookup(fontDict2, c!(b"FontDescriptor"), fontDesc, 0);
        if self.Object_isDict(value_4) != 0 {
            let value_5 = self.Object_dictLookupNF(fontDesc, c!(b"FontFile"), obj3);
            if self.Object_isRef(value_5) != 0 {
                self.Object_getRef(obj3, embID);
                if expectedType as i32 != 1 {
                    err = 1;
                }
            }
            self.Object_free(obj3);
            if self.external.c.memory.get(embID.num()) == -1 && {
                let value_6 = self.Object_dictLookupNF(fontDesc, c!(b"FontFile2"), obj3);
                self.Object_isRef(value_6) != 0
            } {
                self.Object_getRef(obj3, embID);
                if isType0 != 0 {
                    expectedType = 10;
                } else if expectedType as i32 != 5 {
                    err = 1;
                }
            }
            self.Object_free(obj3);
            if self.external.c.memory.get(embID.num()) == -1 && {
                let value_7 = self.Object_dictLookupNF(fontDesc, c!(b"FontFile3"), obj3);
                self.Object_isRef(value_7) != 0
            } {
                self.Object_getRef(obj3, embID);
                let value_8 = self.Object_fetch(obj3, xref, obj4, 0);
                if self.Object_isStream(value_8) != 0 {
                    let value_9 = self.Object_streamGetDict(obj4);
                    self.Dict_lookup(value_9, c!(b"Subtype"), subtype, 0);
                    if self.Object_isName_2(subtype, c!(b"Type1")) != 0 {
                        if expectedType as i32 != 1 {
                            err = 1;
                            expectedType = if isType0 != 0 { 7 } else { 1 };
                        }
                    } else if self.Object_isName_2(subtype, c!(b"Type1C")) != 0 {
                        if expectedType as i32 == 1 {
                            expectedType = 2;
                        } else if expectedType as i32 != 2 {
                            err = 1;
                            expectedType = if isType0 != 0 { 8 } else { 2 };
                        }
                    } else if self.Object_isName_2(subtype, c!(b"TrueType")) != 0 {
                        if expectedType as i32 != 5 {
                            err = 1;
                            expectedType = if isType0 != 0 { 10 } else { 5 };
                        }
                    } else if self.Object_isName_2(subtype, c!(b"CIDFontType0C")) != 0 {
                        if expectedType as i32 == 7 {
                            expectedType = 8;
                        } else {
                            err = 1;
                            expectedType = if isType0 != 0 { 8 } else { 2 };
                        }
                    } else if self.Object_isName_2(subtype, c!(b"OpenType")) != 0 {
                        if expectedType as i32 == 5 {
                            expectedType = 6;
                        } else if expectedType as i32 == 1 {
                            expectedType = 3;
                        } else if expectedType as i32 == 7 {
                            expectedType = 9;
                        } else if expectedType as i32 == 10 {
                            expectedType = 11;
                        } else {
                            err = 1;
                        }
                    } else {
                        let value_10 = if self.Object_isName(subtype) != 0 { self.Object_getName(subtype) } else { c!(b"???") };
                        self.c_error(1, -1, c!(b"Unknown font type '{0:s}'"), &[value_10.into()]);
                    }
                    self.Object_free(subtype);
                }
                self.Object_free(obj4);
            }
            self.Object_free(obj3);
        }
        self.Object_free(fontDesc);
        t = 0;
        if self.external.c.memory.get(embID.num()) >= 0 {
            self.Object_initRef(obj3, self.external.c.memory.get(embID.num()), self.external.c.memory.get(embID.gen_()));
            self.Object_fetch(obj3, xref, obj4, 0);
            if self.Object_isStream(obj4) != 0 {
                self.Object_streamReset(obj4);
                let value_11 = self.Object_getStream(obj4).cast::<Void>();
                fft = self.FoFiIdentifier_identifyStream(READ_FROM_STREAM, value_11);
                self.Object_streamClose(obj4);
                match fft as i32 {
                    0 | 1 => {
                        t = 1;
                    }
                    2 => {
                        t = if isType0 != 0 { 8 } else { 2 };
                    }
                    3 => {
                        t = 8;
                    }
                    4 | 5 => {
                        t = if isType0 != 0 { 10 } else { 5 };
                    }
                    6 => {
                        t = if isType0 != 0 { 9 } else { 3 };
                    }
                    7 => {
                        t = 9;
                    }
                    _ => {
                        self.c_error(1, -1, c!(b"Embedded font file may be invalid"), &[]);
                    }
                }
            }
            self.Object_free(obj4);
            self.Object_free(obj3);
        }
        if t as i32 == 0 {
            t = expectedType;
        }
        if t as i32 != expectedType as i32 {
            err = 1;
        }
        if err != 0 {
            self.c_error(0, -1, c!(b"Mismatch between font type and embedded font file"), &[]);
        }
        self.Object_free(obj2);
        self.Object_free(obj1);
        let result = t;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn Gfx8BitFont_drop(&mut self, this: Ptr<Gfx8BitFont>) {
        self.external.c.memory.set(this.cast::<GfxFont>().class(), 36);
        let mut i: i32 = 0;
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(this.encFree().at(i)) != 0 && !self.external.c.memory.get(this.enc().at(i)).is_null() {
                self.gfree(self.external.c.memory.get(this.enc().at(i)).cast::<Void>());
            }
            i += 1;
        }
        self.CharCodeToUnicode_decRefCnt(self.external.c.memory.get(this.ctu()));
        if self.Object_isDict(this.charProcs()) != 0 {
            self.Object_free(this.charProcs());
        }
        if self.Object_isDict(this.resources()) != 0 {
            self.Object_free(this.resources());
        }
        self.GfxFont_drop(this.cast::<GfxFont>());
    }

    fn Gfx8BitFont_new(&mut self, xref: Ptr<XRef>, tagA: Ptr<i8>, idA: Ptr<Ref>, nameA: Ptr<GString>, typeA: u32, embFontIDA: Ptr<Ref>, fontDict: Ptr<Dict>) -> Ptr<Gfx8BitFont> {
        let made: Ptr<Gfx8BitFont> = self.external.c.memory.malloc(4592).cast::<Gfx8BitFont>();
        self.Gfx8BitFont_init(made, xref, tagA, idA, nameA, typeA, embFontIDA, fontDict);
        made
    }

    pub(crate) fn GfxCIDFont_drop(&mut self, this: Ptr<GfxCIDFont>) {
        self.external.c.memory.set(this.cast::<GfxFont>().class(), 37);
        if !self.external.c.memory.get(this.collection()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.collection()));
        }
        if !self.external.c.memory.get(this.cMap()).is_null() {
            self.CMap_decRefCnt(self.external.c.memory.get(this.cMap()));
        }
        if !self.external.c.memory.get(this.ctu()).is_null() {
            self.CharCodeToUnicode_decRefCnt(self.external.c.memory.get(this.ctu()));
        }
        self.gfree(self.external.c.memory.get(this.widths().exceps()).cast::<Void>());
        self.gfree(self.external.c.memory.get(this.widths().excepsV()).cast::<Void>());
        if !self.external.c.memory.get(this.cidToGID()).is_null() {
            self.gfree(self.external.c.memory.get(this.cidToGID()).cast::<Void>());
        }
        self.GfxFont_drop(this.cast::<GfxFont>());
    }

    fn GfxCIDFont_new(&mut self, xref: Ptr<XRef>, tagA: Ptr<i8>, idA: Ptr<Ref>, nameA: Ptr<GString>, typeA: u32, embFontIDA: Ptr<Ref>, fontDict: Ptr<Dict>) -> Ptr<GfxCIDFont> {
        let made: Ptr<GfxCIDFont> = self.external.c.memory.malloc(288).cast::<GfxCIDFont>();
        self.GfxCIDFont_init(made, xref, tagA, idA, nameA, typeA, embFontIDA, fontDict);
        made
    }

    pub(crate) fn readFromStream(&mut self, data: Ptr<Void>) -> i32 {
        self.Stream_getChar_virtual(data.cast::<Stream>())
    }

    pub(crate) fn GfxFont_drop(&mut self, this: Ptr<GfxFont>) {
        self.external.c.memory.set(this.class(), 35);
        self.GString_delete(self.external.c.memory.get(this.tag()));
        if !self.external.c.memory.get(this.name()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.name()));
        }
        if !self.external.c.memory.get(this.embFontName()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.embFontName()));
        }
    }

    fn Gfx8BitFont_init(&mut self, this: Ptr<Gfx8BitFont>, xref: Ptr<XRef>, tagA: Ptr<i8>, idA_from: Ptr<Ref>, nameA: Ptr<GString>, typeA: u32, embFontIDA_from: Ptr<Ref>, fontDict: Ptr<Dict>) {
        let frame = self.external.c.memory.enter();
        let idA = self.external.c.memory.local::<Ref>(1);
        let embFontIDA = self.external.c.memory.local::<Ref>(1);
        let len = self.external.c.memory.local::<i32>(1);
        let code2 = self.external.c.memory.local::<i32>(1);
        let toUnicode = self.external.c.memory.local::<u32>(256);
        let uBuf = self.external.c.memory.local::<u32>(8);
        let w = self.external.c.memory.local::<u16>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        self.external.c.memory.copy(idA, idA_from);
        self.external.c.memory.copy(embFontIDA, embFontIDA_from);
        self.GfxFont_init(this.cast::<GfxFont>(), tagA, idA, nameA, typeA, embFontIDA);
        self.external.c.memory.set(this.cast::<GfxFont>().class(), 36);
        self.Object_init(this.charProcs());
        self.Object_init(this.resources());
        let mut name2: Ptr<GString> = Ptr::null();
        let mut builtinFont: Ptr<BuiltinFont> = Ptr::null();
        let mut baseEnc: Ptr<Ptr<i8>> = Ptr::null();
        let mut buf: Ptr<i8> = Ptr::null();
        let mut ffT1: Ptr<FoFiType1> = Ptr::null();
        let mut ffT1C: Ptr<FoFiType1C> = Ptr::null();
        let mut code: i32 = 0;
        let mut charName: Ptr<i8> = Ptr::null();
        let mut missing: i32 = 0;
        let mut hex: i32 = 0;
        let mut utu: Ptr<CharCodeToUnicode> = Ptr::null();
        let mut ctu2: Ptr<CharCodeToUnicode> = Ptr::null();
        let mut mul: f64 = 0.0;
        let mut firstChar: i32 = 0;
        let mut lastChar: i32 = 0;
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut m: i32 = 0;
        self.external.c.memory.set(this.ctu(), Ptr::null());
        self.external.c.memory.set(this.base14(), Ptr::null());
        if !self.external.c.memory.get(this.cast::<GfxFont>().name()).is_null() {
            name2 = self.GString_copy(self.external.c.memory.get(this.cast::<GfxFont>().name()));
            i = 0;
            while i < self.GString_getLength(name2) {
                if self.GString_getChar(name2, i) as i32 == b' ' as i32 {
                    self.GString_del(name2, i, 1);
                } else {
                    i += 1;
                }
            }
            a = 0;
            b = 65;
            while b - a > 1 {
                m = (a + b) / 2;
                if self.GString_cmp_2(name2, self.external.c.memory.get(self.external.c.base14FontMap.at(m).altName())) >= 0 {
                    a = m;
                } else {
                    b = m;
                }
            }
            if self.GString_cmp_2(name2, self.external.c.memory.get(self.external.c.base14FontMap.at(a).altName())) == 0 {
                self.external.c.memory.set(this.base14(), self.external.c.base14FontMap.at(a));
            }
            self.GString_delete(name2);
        }
        builtinFont = Ptr::null();
        if !self.external.c.memory.get(this.base14()).is_null() {
            i = 0;
            'repeat: while i < 14 {
                if self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.memory.get(this.base14()).base14Name()), self.external.c.memory.get(self.external.c.builtinFonts.at(i).name())) == 0 {
                    builtinFont = self.external.c.builtinFonts.at(i);
                    break 'repeat;
                }
                i += 1;
            }
        }
        if !builtinFont.is_null() {
            self.external.c.memory.set(this.cast::<GfxFont>().missingWidth(), self.external.c.memory.get(builtinFont.missingWidth()) as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().ascent(), 0.001 * self.external.c.memory.get(builtinFont.ascent()) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().descent(), 0.001 * self.external.c.memory.get(builtinFont.descent()) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().declaredAscent(), self.external.c.memory.get(this.cast::<GfxFont>().ascent()));
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox(), 0.001 * self.external.c.memory.get(builtinFont.bbox()) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(1), 0.001 * self.external.c.memory.get(builtinFont.bbox().at(1)) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(2), 0.001 * self.external.c.memory.get(builtinFont.bbox().at(2)) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(3), 0.001 * self.external.c.memory.get(builtinFont.bbox().at(3)) as i32 as f64);
        } else {
            self.external.c.memory.set(this.cast::<GfxFont>().missingWidth(), 0.0);
            self.external.c.memory.set(this.cast::<GfxFont>().ascent(), 0.75);
            self.external.c.memory.set(this.cast::<GfxFont>().descent(), -0.25);
            self.external.c.memory.set(this.cast::<GfxFont>().declaredAscent(), self.external.c.memory.get(this.cast::<GfxFont>().ascent()));
            let value = 0.0;
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(3), value);
            let value_2 = value;
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(2), value_2);
            let value_3 = value_2;
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(1), value_3);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox(), value_3);
        }
        self.GfxFont_readFontDescriptor(this.cast::<GfxFont>(), xref, fontDict);
        if !builtinFont.is_null() {
            self.external.c.memory.set(this.cast::<GfxFont>().ascent(), 0.001 * self.external.c.memory.get(builtinFont.ascent()) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().descent(), 0.001 * self.external.c.memory.get(builtinFont.descent()) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().declaredAscent(), self.external.c.memory.get(this.cast::<GfxFont>().ascent()));
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox(), 0.001 * self.external.c.memory.get(builtinFont.bbox()) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(1), 0.001 * self.external.c.memory.get(builtinFont.bbox().at(1)) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(2), 0.001 * self.external.c.memory.get(builtinFont.bbox().at(2)) as i32 as f64);
            self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(3), 0.001 * self.external.c.memory.get(builtinFont.bbox().at(3)) as i32 as f64);
        }
        let value_4 = 1.0;
        self.external.c.memory.set(this.cast::<GfxFont>().fontMat().at(3), value_4);
        self.external.c.memory.set(this.cast::<GfxFont>().fontMat(), value_4);
        let value_5 = 0.0;
        self.external.c.memory.set(this.cast::<GfxFont>().fontMat().at(5), value_5);
        let value_6 = value_5;
        self.external.c.memory.set(this.cast::<GfxFont>().fontMat().at(4), value_6);
        let value_7 = value_6;
        self.external.c.memory.set(this.cast::<GfxFont>().fontMat().at(2), value_7);
        self.external.c.memory.set(this.cast::<GfxFont>().fontMat().at(1), value_7);
        let value_8 = self.Dict_lookup(fontDict, c!(b"FontMatrix"), obj1, 0);
        if self.Object_isArray(value_8) != 0 {
            i = 0;
            while i < 6 && i < self.Object_arrayGetLength(obj1) {
                let value_9 = self.Object_arrayGet(obj1, i, obj2, 0);
                if self.Object_isNum(value_9) != 0 {
                    let value_10 = self.Object_getNum(obj2);
                    self.external.c.memory.set(this.cast::<GfxFont>().fontMat().at(i), value_10);
                }
                self.Object_free(obj2);
                i += 1;
            }
        }
        self.Object_free(obj1);
        if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 4 {
            let value_11 = self.Dict_lookup(fontDict, c!(b"FontBBox"), obj1, 0);
            if self.Object_isArray(value_11) != 0 {
                i = 0;
                while i < 4 && i < self.Object_arrayGetLength(obj1) {
                    let value_12 = self.Object_arrayGet(obj1, i, obj2, 0);
                    if self.Object_isNum(value_12) != 0 {
                        let value_13 = self.Object_getNum(obj2);
                        self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(i), value_13);
                    }
                    self.Object_free(obj2);
                    i += 1;
                }
            }
            self.Object_free(obj1);
            let value_14 = self.Dict_lookup(fontDict, c!(b"CharProcs"), this.charProcs(), 0);
            if self.Object_isDict(value_14) == 0 {
                self.c_error(1, -1, c!(b"Missing or invalid CharProcs dictionary in Type 3 font"), &[]);
                self.Object_free(this.charProcs());
            }
            let value_15 = self.Dict_lookup(fontDict, c!(b"Resources"), this.resources(), 0);
            if self.Object_isDict(value_15) == 0 {
                self.Object_free(this.resources());
            }
        }
        self.external.c.memory.set(this.hasEncoding(), 0);
        self.external.c.memory.set(this.usesMacRomanEnc(), 0);
        baseEnc = Ptr::null();
        self.external.c.memory.set(this.baseEncFromFontFile(), 0);
        self.Dict_lookup(fontDict, c!(b"Encoding"), obj1, 0);
        if self.Object_isDict(obj1) != 0 {
            self.Object_dictLookup(obj1, c!(b"BaseEncoding"), obj2, 0);
            if self.Object_isName_2(obj2, c!(b"MacRomanEncoding")) != 0 {
                self.external.c.memory.set(this.hasEncoding(), 1);
                self.external.c.memory.set(this.usesMacRomanEnc(), 1);
                baseEnc = self.external.c.macRomanEncoding;
            } else if self.Object_isName_2(obj2, c!(b"MacExpertEncoding")) != 0 {
                self.external.c.memory.set(this.hasEncoding(), 1);
                baseEnc = self.external.c.macExpertEncoding;
            } else if self.Object_isName_2(obj2, c!(b"WinAnsiEncoding")) != 0 {
                self.external.c.memory.set(this.hasEncoding(), 1);
                baseEnc = self.external.c.winAnsiEncoding;
            }
            self.Object_free(obj2);
        } else if self.Object_isName_2(obj1, c!(b"MacRomanEncoding")) != 0 {
            self.external.c.memory.set(this.hasEncoding(), 1);
            self.external.c.memory.set(this.usesMacRomanEnc(), 1);
            baseEnc = self.external.c.macRomanEncoding;
        } else if self.Object_isName_2(obj1, c!(b"MacExpertEncoding")) != 0 {
            self.external.c.memory.set(this.hasEncoding(), 1);
            baseEnc = self.external.c.macExpertEncoding;
        } else if self.Object_isName_2(obj1, c!(b"WinAnsiEncoding")) != 0 {
            self.external.c.memory.set(this.hasEncoding(), 1);
            baseEnc = self.external.c.winAnsiEncoding;
        }
        ffT1 = Ptr::null();
        ffT1C = Ptr::null();
        buf = Ptr::null();
        if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 1 && self.external.c.memory.get(this.cast::<GfxFont>().embFontID().num()) >= 0 {
            buf = self.GfxFont_readEmbFontFile(this.cast::<GfxFont>(), xref, len);
            if !buf.is_null() {
                ffT1 = self.FoFiType1_make(buf, self.external.c.memory.get(len));
                if !ffT1.is_null() {
                    if !self.FoFiType1_getName(ffT1).is_null() {
                        if !self.external.c.memory.get(this.cast::<GfxFont>().embFontName()).is_null() {
                            self.GString_delete(self.external.c.memory.get(this.cast::<GfxFont>().embFontName()));
                        }
                        let value_16 = self.FoFiType1_getName(ffT1);
                        let value_17 = self.GString_new_2(value_16);
                        self.external.c.memory.set(this.cast::<GfxFont>().embFontName(), value_17);
                    }
                    if baseEnc.is_null() {
                        baseEnc = self.FoFiType1_getEncoding(ffT1);
                        self.external.c.memory.set(this.baseEncFromFontFile(), 1);
                    }
                }
                self.gfree(buf.cast::<Void>());
            }
        } else if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 2 && self.external.c.memory.get(this.cast::<GfxFont>().embFontID().num()) >= 0 {
            buf = self.GfxFont_readEmbFontFile(this.cast::<GfxFont>(), xref, len);
            if !buf.is_null() {
                ffT1C = self.FoFiType1C_make(buf, self.external.c.memory.get(len));
                if !ffT1C.is_null() {
                    if !self.FoFiType1C_getName(ffT1C).is_null() {
                        if !self.external.c.memory.get(this.cast::<GfxFont>().embFontName()).is_null() {
                            self.GString_delete(self.external.c.memory.get(this.cast::<GfxFont>().embFontName()));
                        }
                        let value_18 = self.FoFiType1C_getName(ffT1C);
                        let value_19 = self.GString_new_2(value_18);
                        self.external.c.memory.set(this.cast::<GfxFont>().embFontName(), value_19);
                    }
                    if baseEnc.is_null() {
                        baseEnc = self.FoFiType1C_getEncoding(ffT1C);
                        self.external.c.memory.set(this.baseEncFromFontFile(), 1);
                    }
                }
                self.gfree(buf.cast::<Void>());
            }
        }
        if baseEnc.is_null() {
            if !builtinFont.is_null() && self.external.c.memory.get(this.cast::<GfxFont>().embFontID().num()) < 0 {
                baseEnc = self.external.c.memory.get(builtinFont.defaultBaseEnc());
                self.external.c.memory.set(this.hasEncoding(), 1);
            } else if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 5 {
                baseEnc = self.external.c.winAnsiEncoding;
            } else {
                baseEnc = self.external.c.standardEncoding;
            }
        }
        i = 0;
        while i < 256 {
            self.external.c.memory.set(this.enc().at(i), self.external.c.memory.get(baseEnc.at(i)));
            let value_20 = self.external.c.memory.get(this.baseEncFromFontFile()) as i8;
            self.external.c.memory.set(this.encFree().at(i), value_20);
            if value_20 != 0 && !self.external.c.memory.get(this.enc().at(i)).is_null() {
                let value_21 = self.copyString(self.external.c.memory.get(baseEnc.at(i)));
                self.external.c.memory.set(this.enc().at(i), value_21);
            }
            i += 1;
        }
        if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 2 && self.external.c.memory.get(this.cast::<GfxFont>().embFontID().num()) >= 0 && self.external.c.memory.get(this.baseEncFromFontFile()) != 0 {
            i = 0;
            while i < 256 {
                if self.external.c.memory.get(this.enc().at(i)).is_null() && !self.external.c.memory.get(self.external.c.standardEncoding.at(i)).is_null() {
                    self.external.c.memory.set(this.enc().at(i), self.external.c.memory.get(self.external.c.standardEncoding.at(i)));
                    self.external.c.memory.set(this.encFree().at(i), 0);
                }
                i += 1;
            }
        }
        if self.Object_isDict(obj1) != 0 {
            self.Object_dictLookup(obj1, c!(b"Differences"), obj2, 0);
            if self.Object_isArray(obj2) != 0 {
                self.external.c.memory.set(this.hasEncoding(), 1);
                code = 0;
                i = 0;
                while i < self.Object_arrayGetLength(obj2) {
                    self.Object_arrayGet(obj2, i, obj3, 0);
                    if self.Object_isInt(obj3) != 0 {
                        code = self.Object_getInt(obj3);
                    } else if self.Object_isName(obj3) != 0 {
                        if code >= 0 && code < 256 {
                            if self.external.c.memory.get(this.encFree().at(code)) != 0 {
                                self.gfree(self.external.c.memory.get(this.enc().at(code)).cast::<Void>());
                            }
                            let value_22 = self.Object_getName(obj3);
                            let value_23 = self.copyString(value_22);
                            self.external.c.memory.set(this.enc().at(code), value_23);
                            self.external.c.memory.set(this.encFree().at(code), 1);
                        }
                        code += 1;
                    } else {
                        let value_24 = self.Object_getTypeName(obj3);
                        self.c_error(1, -1, c!(b"Wrong type in font encoding resource differences ({0:s})"), &[value_24.into()]);
                    }
                    self.Object_free(obj3);
                    i += 1;
                }
            }
            self.Object_free(obj2);
        }
        self.Object_free(obj1);
        if !ffT1.is_null() {
            self.FoFiType1_delete(ffT1);
        }
        if !ffT1C.is_null() {
            self.FoFiType1C_delete(ffT1C);
        }
        hex = 0;
        missing = hex;
        code = 0;
        while code < 256 {
            charName = self.external.c.memory.get(this.enc().at(code));
            if !charName.is_null() {
                let value_25 = self.GlobalParams_mapNameToUnicode(self.external.c.globalParams, charName);
                self.external.c.memory.set(toUnicode.at(code), value_25);
                if value_25 == 0 && self.external.c.memory.strcmp(charName, c!(b".notdef")) != 0 {
                    if self.external.c.memory.strlen(charName) == 3 && self.external.c.memory.isalpha(self.external.c.memory.get(charName) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(1)) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(2)) as i32 & 255) != 0 && (self.external.c.memory.get(charName.at(1)) as i32 >= b'a' as i32 && (self.external.c.memory.get(charName.at(1)) as i32) <= b'f' as i32 || self.external.c.memory.get(charName.at(1)) as i32 >= b'A' as i32 && (self.external.c.memory.get(charName.at(1)) as i32) <= b'F' as i32 || self.external.c.memory.get(charName.at(2)) as i32 >= b'a' as i32 && (self.external.c.memory.get(charName.at(2)) as i32) <= b'f' as i32 || self.external.c.memory.get(charName.at(2)) as i32 >= b'A' as i32 && (self.external.c.memory.get(charName.at(2)) as i32) <= b'F' as i32) || self.external.c.memory.strlen(charName) == 2 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(1)) as i32 & 255) != 0 && (self.external.c.memory.get(charName) as i32 >= b'a' as i32 && (self.external.c.memory.get(charName) as i32) <= b'f' as i32 || self.external.c.memory.get(charName) as i32 >= b'A' as i32 && (self.external.c.memory.get(charName) as i32) <= b'F' as i32 || self.external.c.memory.get(charName.at(1)) as i32 >= b'a' as i32 && (self.external.c.memory.get(charName.at(1)) as i32) <= b'f' as i32 || self.external.c.memory.get(charName.at(1)) as i32 >= b'A' as i32 && (self.external.c.memory.get(charName.at(1)) as i32) <= b'F' as i32) {
                        hex = 1;
                    }
                    missing = 1;
                }
            } else {
                self.external.c.memory.set(toUnicode.at(code), 0);
            }
            code += 1;
        }
        self.external.c.memory.set(this.usedNumericHeuristic(), 0);
        if missing != 0 && self.GlobalParams_getMapNumericCharNames(self.external.c.globalParams) != 0 {
            code = 0;
            while code < 256 {
                charName = self.external.c.memory.get(this.enc().at(code));
                if !charName.is_null() && self.external.c.memory.get(toUnicode.at(code)) == 0 && self.external.c.memory.strcmp(charName, c!(b".notdef")) != 0 {
                    n = self.external.c.memory.strlen(charName) as i32;
                    self.external.c.memory.set(code2, -1);
                    if hex != 0 && n == 3 && self.external.c.memory.isalpha(self.external.c.memory.get(charName) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(1)) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(2)) as i32 & 255) != 0 {
                        self.external.c.memory.sscanf(charName.at(1), c!(b"%x"), &[code2.into()]);
                    } else if hex != 0 && n == 2 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(1)) as i32 & 255) != 0 {
                        self.external.c.memory.sscanf(charName, c!(b"%x"), &[code2.into()]);
                    } else if hex == 0 && n >= 2 && n <= 4 && self.external.c.memory.isdigit(self.external.c.memory.get(charName) as i32 & 255) != 0 && self.external.c.memory.isdigit(self.external.c.memory.get(charName.at(1)) as i32 & 255) != 0 {
                        let value_26 = self.external.c.memory.atoi(charName);
                        self.external.c.memory.set(code2, value_26);
                    } else if n >= 3 && n <= 5 && self.external.c.memory.isdigit(self.external.c.memory.get(charName.at(1)) as i32 & 255) != 0 && self.external.c.memory.isdigit(self.external.c.memory.get(charName.at(2)) as i32 & 255) != 0 {
                        let value_27 = self.external.c.memory.atoi(charName.at(1));
                        self.external.c.memory.set(code2, value_27);
                    } else if n >= 4 && n <= 6 && self.external.c.memory.isdigit(self.external.c.memory.get(charName.at(2)) as i32 & 255) != 0 && self.external.c.memory.isdigit(self.external.c.memory.get(charName.at(3)) as i32 & 255) != 0 {
                        let value_28 = self.external.c.memory.atoi(charName.at(2));
                        self.external.c.memory.set(code2, value_28);
                    } else if n >= 7 && self.external.c.memory.get(charName) as i32 == b'u' as i32 && self.external.c.memory.get(charName.at(1)) as i32 == b'n' as i32 && self.external.c.memory.get(charName.at(2)) as i32 == b'i' as i32 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(3)) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(4)) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(5)) as i32 & 255) != 0 && self.external.c.memory.isxdigit(self.external.c.memory.get(charName.at(6)) as i32 & 255) != 0 {
                        self.external.c.memory.sscanf(charName.at(3), c!(b"%x"), &[code2.into()]);
                    }
                    if self.external.c.memory.get(code2) >= 0 && self.external.c.memory.get(code2) <= 65535 {
                        self.external.c.memory.set(toUnicode.at(code), self.external.c.memory.get(code2) as u32);
                        self.external.c.memory.set(this.usedNumericHeuristic(), 1);
                    }
                }
                code += 1;
            }
        } else if missing != 0 && self.GlobalParams_getMapUnknownCharNames(self.external.c.globalParams) != 0 {
            code = 0;
            while code < 256 {
                if self.external.c.memory.get(toUnicode.at(code)) == 0 {
                    self.external.c.memory.set(toUnicode.at(code), code as u32);
                }
                code += 1;
            }
        }
        let value_29 = self.CharCodeToUnicode_make8BitToUnicode(toUnicode);
        self.external.c.memory.set(this.ctu(), value_29);
        self.GfxFont_readToUnicodeCMap(this.cast::<GfxFont>(), fontDict, 8, self.external.c.memory.get(this.ctu()));
        if !self.external.c.memory.get(this.cast::<GfxFont>().name()).is_null() && {
            utu = self.GlobalParams_getUnicodeToUnicode(self.external.c.globalParams, self.external.c.memory.get(this.cast::<GfxFont>().name()));
            !utu.is_null()
        } {
            i = 0;
            while i < 256 {
                self.external.c.memory.set(toUnicode.at(i), 0);
                i += 1;
            }
            ctu2 = self.CharCodeToUnicode_make8BitToUnicode(toUnicode);
            i = 0;
            while i < 256 {
                n = self.CharCodeToUnicode_mapToUnicode(self.external.c.memory.get(this.ctu()), i as u32, uBuf, 8);
                if n >= 1 {
                    n = self.CharCodeToUnicode_mapToUnicode(utu, self.external.c.memory.get(uBuf), uBuf, 8);
                    if n >= 1 {
                        self.CharCodeToUnicode_setMapping(ctu2, i as u32, uBuf, n);
                    }
                }
                i += 1;
            }
            self.CharCodeToUnicode_decRefCnt(utu);
            self.CharCodeToUnicode_delete(self.external.c.memory.get(this.ctu()));
            self.external.c.memory.set(this.ctu(), ctu2);
        }
        code = 0;
        while code < 256 {
            self.external.c.memory.set(this.widths().at(code), self.external.c.memory.get(this.cast::<GfxFont>().missingWidth()) * 0.001);
            code += 1;
        }
        self.Dict_lookup(fontDict, c!(b"FirstChar"), obj1, 0);
        firstChar = if self.Object_isInt(obj1) != 0 { self.Object_getInt(obj1) } else { 0 };
        self.Object_free(obj1);
        if firstChar < 0 || firstChar > 255 {
            firstChar = 0;
        }
        self.Dict_lookup(fontDict, c!(b"LastChar"), obj1, 0);
        lastChar = if self.Object_isInt(obj1) != 0 { self.Object_getInt(obj1) } else { 255 };
        self.Object_free(obj1);
        if lastChar < 0 || lastChar > 255 {
            lastChar = 255;
        }
        mul = if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 4 { self.external.c.memory.get(this.cast::<GfxFont>().fontMat()) } else { 0.001 };
        self.Dict_lookup(fontDict, c!(b"Widths"), obj1, 0);
        if self.Object_isArray(obj1) != 0 {
            self.external.c.memory.set(this.cast::<GfxFont>().flags(), self.external.c.memory.get(this.cast::<GfxFont>().flags()) | 1);
            if self.Object_arrayGetLength(obj1) < lastChar - firstChar + 1 {
                lastChar = firstChar + self.Object_arrayGetLength(obj1) - 1;
            }
            code = firstChar;
            while code <= lastChar {
                self.Object_arrayGet(obj1, code - firstChar, obj2, 0);
                if self.Object_isNum(obj2) != 0 {
                    let value_30 = self.Object_getNum(obj2) * mul;
                    self.external.c.memory.set(this.widths().at(code), value_30);
                    if (self.external.c.memory.get(this.widths().at(code)) - self.external.c.memory.get(this.widths().at(firstChar))).abs() > 1.0000000000000001E-5 {
                        self.external.c.memory.set(this.cast::<GfxFont>().flags(), self.external.c.memory.get(this.cast::<GfxFont>().flags()) & -2);
                    }
                }
                self.Object_free(obj2);
                code += 1;
            }
        } else if !builtinFont.is_null() {
            if self.BuiltinFontWidths_getWidth(self.external.c.memory.get(builtinFont.widths()), c!(b"space"), w) != 0 {
                self.external.c.memory.set(this.widths().at(32), 0.001 * self.external.c.memory.get(w) as i32 as f64);
            }
            code = 0;
            while code < 256 {
                if !self.external.c.memory.get(this.enc().at(code)).is_null() && self.BuiltinFontWidths_getWidth(self.external.c.memory.get(builtinFont.widths()), self.external.c.memory.get(this.enc().at(code)), w) != 0 {
                    self.external.c.memory.set(this.widths().at(code), 0.001 * self.external.c.memory.get(w) as i32 as f64);
                }
                code += 1;
            }
        } else {
            if self.GfxFont_isFixedWidth(this.cast::<GfxFont>()) != 0 {
                i = 0;
            } else if self.GfxFont_isSerif(this.cast::<GfxFont>()) != 0 {
                i = 8;
            } else {
                i = 4;
            }
            if self.GfxFont_isBold(this.cast::<GfxFont>()) != 0 {
                i += 2;
            }
            if self.GfxFont_isItalic(this.cast::<GfxFont>()) != 0 {
                i += 1;
            }
            builtinFont = self.external.c.memory.get(self.external.c.builtinFontSubst.at(i));
            if self.BuiltinFontWidths_getWidth(self.external.c.memory.get(builtinFont.widths()), c!(b"space"), w) != 0 {
                self.external.c.memory.set(this.widths().at(32), 0.001 * self.external.c.memory.get(w) as i32 as f64);
            }
            code = 0;
            while code < 256 {
                if !self.external.c.memory.get(this.enc().at(code)).is_null() && self.BuiltinFontWidths_getWidth(self.external.c.memory.get(builtinFont.widths()), self.external.c.memory.get(this.enc().at(code)), w) != 0 {
                    self.external.c.memory.set(this.widths().at(code), 0.001 * self.external.c.memory.get(w) as i32 as f64);
                }
                code += 1;
            }
        }
        self.Object_free(obj1);
        self.external.c.memory.set(this.cast::<GfxFont>().ok(), 1);
        self.external.c.memory.leave(frame);
    }

    fn GfxCIDFont_init(&mut self, this: Ptr<GfxCIDFont>, xref: Ptr<XRef>, tagA: Ptr<i8>, idA_from: Ptr<Ref>, nameA: Ptr<GString>, typeA: u32, embFontIDA_from: Ptr<Ref>, fontDict: Ptr<Dict>) {
        let frame = self.external.c.memory.enter();
        let idA = self.external.c.memory.local::<Ref>(1);
        let embFontIDA = self.external.c.memory.local::<Ref>(1);
        let desFontDictObj = self.external.c.memory.local::<Object>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let obj4 = self.external.c.memory.local::<Object>(1);
        let obj5 = self.external.c.memory.local::<Object>(1);
        let obj6 = self.external.c.memory.local::<Object>(1);
        let uBuf = self.external.c.memory.local::<u32>(8);
        let mut desFontDict: Ptr<Dict> = Ptr::null();
        let mut utu: Ptr<CharCodeToUnicode> = Ptr::null();
        let mut c: u32 = 0;
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        let mut excepsSize: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        self.external.c.memory.copy(idA, idA_from);
        self.external.c.memory.copy(embFontIDA, embFontIDA_from);
        self.GfxFont_init(this.cast::<GfxFont>(), tagA, idA, nameA, typeA, embFontIDA);
        self.external.c.memory.set(this.cast::<GfxFont>().class(), 37);
        self.Object_init(desFontDictObj);
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        self.Object_init(obj4);
        self.Object_init(obj5);
        self.Object_init(obj6);
        self.external.c.memory.set(this.cast::<GfxFont>().missingWidth(), 0.0);
        self.external.c.memory.set(this.cast::<GfxFont>().ascent(), 0.94999999999999996);
        self.external.c.memory.set(this.cast::<GfxFont>().descent(), -0.34999999999999998);
        self.external.c.memory.set(this.cast::<GfxFont>().declaredAscent(), self.external.c.memory.get(this.cast::<GfxFont>().ascent()));
        let value = 0.0;
        self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(3), value);
        let value_2 = value;
        self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(2), value_2);
        let value_3 = value_2;
        self.external.c.memory.set(this.cast::<GfxFont>().fontBBox().at(1), value_3);
        self.external.c.memory.set(this.cast::<GfxFont>().fontBBox(), value_3);
        self.external.c.memory.set(this.collection(), Ptr::null());
        self.external.c.memory.set(this.cMap(), Ptr::null());
        self.external.c.memory.set(this.ctu(), Ptr::null());
        self.external.c.memory.set(this.ctuUsesCharCode(), 1);
        self.external.c.memory.set(this.widths().defWidth(), 1.0);
        self.external.c.memory.set(this.widths().defHeight(), -1.0);
        self.external.c.memory.set(this.widths().defVY(), 0.88);
        self.external.c.memory.set(this.widths().exceps(), Ptr::null());
        self.external.c.memory.set(this.widths().nExceps(), 0);
        self.external.c.memory.set(this.widths().excepsV(), Ptr::null());
        self.external.c.memory.set(this.widths().nExcepsV(), 0);
        self.external.c.memory.set(this.cidToGID(), Ptr::null());
        self.external.c.memory.set(this.cidToGIDLen(), 0);
        'err1: {
            let value_4 = self.Dict_lookup(fontDict, c!(b"DescendantFonts"), obj1, 0);
            if self.Object_isArray(value_4) == 0 || self.Object_arrayGetLength(obj1) == 0 {
                self.c_error(1, -1, c!(b"Missing or empty DescendantFonts entry in Type 0 font"), &[]);
                self.Object_free(obj1);
                break 'err1;
            }
            'err2: {
                let value_5 = self.Object_arrayGet(obj1, 0, desFontDictObj, 0);
                if self.Object_isDict(value_5) == 0 {
                    self.c_error(1, -1, c!(b"Bad descendant font in Type 0 font"), &[]);
                    break 'err2;
                }
                self.Object_free(obj1);
                desFontDict = self.Object_getDict(desFontDictObj);
                self.GfxFont_readFontDescriptor(this.cast::<GfxFont>(), xref, desFontDict);
                let value_6 = self.Dict_lookup(desFontDict, c!(b"CIDSystemInfo"), obj1, 0);
                if self.Object_isDict(value_6) == 0 {
                    self.c_error(1, -1, c!(b"Missing CIDSystemInfo dictionary in Type 0 descendant font"), &[]);
                    break 'err2;
                }
                self.Object_dictLookup(obj1, c!(b"Registry"), obj2, 0);
                self.Object_dictLookup(obj1, c!(b"Ordering"), obj3, 0);
                'err3: {
                    if self.Object_isString(obj2) == 0 || self.Object_isString(obj3) == 0 {
                        self.c_error(1, -1, c!(b"Invalid CIDSystemInfo dictionary in Type 0 descendant font"), &[]);
                        break 'err3;
                    }
                    let value_7 = self.Object_getString(obj2);
                    let value_8 = self.GString_copy(value_7);
                    let value_9 = self.GString_append(value_8, b'-' as i8);
                    let value_10 = self.Object_getString(obj3);
                    let value_11 = self.GString_append_2(value_9, value_10);
                    self.external.c.memory.set(this.collection(), value_11);
                    self.Object_free(obj3);
                    self.Object_free(obj2);
                    self.Object_free(obj1);
                    let value_12 = self.Dict_lookup(fontDict, c!(b"Encoding"), obj1, 0);
                    if self.Object_isNull(value_12) != 0 {
                        self.c_error(1, -1, c!(b"Missing Encoding entry in Type 0 font"), &[]);
                        break 'err2;
                    }
                    let value_13 = self.CMap_parse(Ptr::null(), self.external.c.memory.get(this.collection()), obj1);
                    self.external.c.memory.set(this.cMap(), value_13);
                    if value_13.is_null() {
                        break 'err2;
                    }
                    let value_14 = i32::from(self.Object_isName_2(obj1, c!(b"Identity-H")) != 0 && self.GString_cmp_2(self.external.c.memory.get(this.collection()), c!(b"Adobe-Identity")) == 0);
                    self.external.c.memory.set(this.identityEnc(), value_14);
                    self.Object_free(obj1);
                    self.external.c.memory.set(this.hasIdentityCIDToGID(), 0);
                    self.Dict_lookup(desFontDict, c!(b"CIDToGIDMap"), obj1, 0);
                    if self.Object_isStream(obj1) != 0 {
                        self.external.c.memory.set(this.cidToGIDLen(), 0);
                        i = 64;
                        let value_15 = self.gmallocn(i, 4).cast::<i32>();
                        self.external.c.memory.set(this.cidToGID(), value_15);
                        self.Object_streamReset(obj1);
                        while {
                            c1 = self.Object_streamGetChar(obj1);
                            c1 != -1 && {
                                c2 = self.Object_streamGetChar(obj1);
                                c2 != -1
                            }
                        } {
                            if self.external.c.memory.get(this.cidToGIDLen()) == i {
                                i *= 2;
                                let value_16 = self.greallocn(self.external.c.memory.get(this.cidToGID()).cast::<Void>(), i, 4).cast::<i32>();
                                self.external.c.memory.set(this.cidToGID(), value_16);
                            }
                            let old = self.external.c.memory.get(this.cidToGIDLen());
                            self.external.c.memory.set(this.cidToGIDLen(), old + 1);
                            self.external.c.memory.set(self.external.c.memory.get(this.cidToGID()).at(old), (c1 << 8) + c2);
                        }
                        self.Object_streamClose(obj1);
                        self.external.c.memory.set(this.identityEnc(), 0);
                    } else if self.Object_isName_2(obj1, c!(b"Identity")) != 0 {
                        self.external.c.memory.set(this.hasIdentityCIDToGID(), 1);
                    } else if self.Object_isNull(obj1) == 0 {
                        self.c_error(1, -1, c!(b"Invalid CIDToGIDMap entry in CID font"), &[]);
                    }
                    self.Object_free(obj1);
                    self.external.c.memory.set(this.hasKnownCollection(), 0);
                    if self.GlobalParams_getUseTrueTypeUnicodeMapping(self.external.c.globalParams) != 0 {
                        self.GfxCIDFont_readTrueTypeUnicodeMapping(this, xref);
                    }
                    if self.external.c.memory.get(this.ctu()).is_null() {
                        let value_17 = self.GfxFont_readToUnicodeCMap(this.cast::<GfxFont>(), fontDict, 16, Ptr::null());
                        self.external.c.memory.set(this.ctu(), value_17);
                    }
                    if self.external.c.memory.get(this.ctu()).is_null() {
                        self.external.c.memory.set(this.ctuUsesCharCode(), 0);
                        if self.GString_cmp_2(self.external.c.memory.get(this.collection()), c!(b"Adobe-Identity")) == 0 || self.GString_cmp_2(self.external.c.memory.get(this.collection()), c!(b"Adobe-UCS")) == 0 {
                            let value_18 = self.CharCodeToUnicode_makeIdentityMapping();
                            self.external.c.memory.set(this.ctu(), value_18);
                        } else {
                            let value_19 = self.GlobalParams_getCIDToUnicode(self.external.c.globalParams, self.external.c.memory.get(this.collection()));
                            self.external.c.memory.set(this.ctu(), value_19);
                            if !value_19.is_null() {
                                self.external.c.memory.set(this.hasKnownCollection(), 1);
                            } else {
                                self.c_error(1, -1, c!(b"Unknown character collection '{0:t}'"), &[self.external.c.memory.get(this.collection()).into()]);
                                let value_20 = self.CharCodeToUnicode_makeIdentityMapping();
                                self.external.c.memory.set(this.ctu(), value_20);
                            }
                        }
                    }
                    if !self.external.c.memory.get(this.cast::<GfxFont>().name()).is_null() && {
                        utu = self.GlobalParams_getUnicodeToUnicode(self.external.c.globalParams, self.external.c.memory.get(this.cast::<GfxFont>().name()));
                        !utu.is_null()
                    } {
                        if !self.external.c.memory.get(this.ctu()).is_null() {
                            if self.CharCodeToUnicode_isIdentity(self.external.c.memory.get(this.ctu())) != 0 {
                                self.CharCodeToUnicode_decRefCnt(self.external.c.memory.get(this.ctu()));
                                self.external.c.memory.set(this.ctu(), utu);
                            } else {
                                c = 0;
                                while c < self.CharCodeToUnicode_getLength(self.external.c.memory.get(this.ctu())) {
                                    n = self.CharCodeToUnicode_mapToUnicode(self.external.c.memory.get(this.ctu()), c, uBuf, 8);
                                    if n >= 1 {
                                        n = self.CharCodeToUnicode_mapToUnicode(utu, self.external.c.memory.get(uBuf), uBuf, 8);
                                        if n >= 1 {
                                            self.CharCodeToUnicode_setMapping(self.external.c.memory.get(this.ctu()), c, uBuf, n);
                                        }
                                    }
                                    c = c.wrapping_add(1);
                                }
                                self.CharCodeToUnicode_decRefCnt(utu);
                            }
                        } else {
                            self.external.c.memory.set(this.ctu(), utu);
                        }
                    }
                    let value_21 = self.Dict_lookup(desFontDict, c!(b"DW"), obj1, 0);
                    if self.Object_isNum(value_21) != 0 {
                        let value_22 = self.Object_getNum(obj1) * 0.001;
                        self.external.c.memory.set(this.widths().defWidth(), value_22);
                    }
                    self.Object_free(obj1);
                    let value_23 = self.Dict_lookup(desFontDict, c!(b"W"), obj1, 0);
                    if self.Object_isArray(value_23) != 0 {
                        excepsSize = 0;
                        i = 0;
                        while i + 1 < self.Object_arrayGetLength(obj1) {
                            self.Object_arrayGet(obj1, i, obj2, 0);
                            self.Object_arrayGet(obj1, i + 1, obj3, 0);
                            if self.Object_isInt(obj2) != 0 && self.Object_isInt(obj3) != 0 && i + 2 < self.Object_arrayGetLength(obj1) {
                                let value_24 = self.Object_arrayGet(obj1, i + 2, obj4, 0);
                                if self.Object_isNum(value_24) != 0 {
                                    if self.external.c.memory.get(this.widths().nExceps()) == excepsSize {
                                        excepsSize += 16;
                                        let value_25 = self.greallocn(self.external.c.memory.get(this.widths().exceps()).cast::<Void>(), excepsSize, 16).cast::<GfxFontCIDWidthExcep>();
                                        self.external.c.memory.set(this.widths().exceps(), value_25);
                                    }
                                    let value_26 = self.Object_getInt(obj2) as u32;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().exceps()).at(self.external.c.memory.get(this.widths().nExceps())).first(), value_26);
                                    let value_27 = self.Object_getInt(obj3) as u32;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().exceps()).at(self.external.c.memory.get(this.widths().nExceps())).last(), value_27);
                                    let value_28 = self.Object_getNum(obj4) * 0.001;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().exceps()).at(self.external.c.memory.get(this.widths().nExceps())).width(), value_28);
                                    self.external.c.memory.set(this.widths().nExceps(), self.external.c.memory.get(this.widths().nExceps()) + 1);
                                } else {
                                    self.c_error(1, -1, c!(b"Bad widths array in Type 0 font"), &[]);
                                }
                                self.Object_free(obj4);
                                i += 3;
                            } else if self.Object_isInt(obj2) != 0 && self.Object_isArray(obj3) != 0 {
                                if self.external.c.memory.get(this.widths().nExceps()) + self.Object_arrayGetLength(obj3) > excepsSize {
                                    excepsSize = self.external.c.memory.get(this.widths().nExceps()) + self.Object_arrayGetLength(obj3) + 15 & -16;
                                    let value_29 = self.greallocn(self.external.c.memory.get(this.widths().exceps()).cast::<Void>(), excepsSize, 16).cast::<GfxFontCIDWidthExcep>();
                                    self.external.c.memory.set(this.widths().exceps(), value_29);
                                }
                                j = self.Object_getInt(obj2);
                                k = 0;
                                while k < self.Object_arrayGetLength(obj3) {
                                    let value_30 = self.Object_arrayGet(obj3, k, obj4, 0);
                                    if self.Object_isNum(value_30) != 0 {
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().exceps()).at(self.external.c.memory.get(this.widths().nExceps())).first(), j as u32);
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().exceps()).at(self.external.c.memory.get(this.widths().nExceps())).last(), j as u32);
                                        let value_31 = self.Object_getNum(obj4) * 0.001;
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().exceps()).at(self.external.c.memory.get(this.widths().nExceps())).width(), value_31);
                                        j += 1;
                                        self.external.c.memory.set(this.widths().nExceps(), self.external.c.memory.get(this.widths().nExceps()) + 1);
                                    } else {
                                        self.c_error(1, -1, c!(b"Bad widths array in Type 0 font"), &[]);
                                    }
                                    self.Object_free(obj4);
                                    k += 1;
                                }
                                i += 2;
                            } else {
                                self.c_error(1, -1, c!(b"Bad widths array in Type 0 font"), &[]);
                                i += 1;
                            }
                            self.Object_free(obj3);
                            self.Object_free(obj2);
                        }
                    }
                    self.Object_free(obj1);
                    let value_32 = self.Dict_lookup(desFontDict, c!(b"DW2"), obj1, 0);
                    if self.Object_isArray(value_32) != 0 && self.Object_arrayGetLength(obj1) == 2 {
                        let value_33 = self.Object_arrayGet(obj1, 0, obj2, 0);
                        if self.Object_isNum(value_33) != 0 {
                            let value_34 = self.Object_getNum(obj2) * 0.001;
                            self.external.c.memory.set(this.widths().defVY(), value_34);
                        }
                        self.Object_free(obj2);
                        let value_35 = self.Object_arrayGet(obj1, 1, obj2, 0);
                        if self.Object_isNum(value_35) != 0 {
                            let value_36 = self.Object_getNum(obj2) * 0.001;
                            self.external.c.memory.set(this.widths().defHeight(), value_36);
                        }
                        self.Object_free(obj2);
                    }
                    self.Object_free(obj1);
                    let value_37 = self.Dict_lookup(desFontDict, c!(b"W2"), obj1, 0);
                    if self.Object_isArray(value_37) != 0 {
                        excepsSize = 0;
                        i = 0;
                        while i + 1 < self.Object_arrayGetLength(obj1) {
                            self.Object_arrayGet(obj1, i, obj2, 0);
                            self.Object_arrayGet(obj1, i + 1, obj3, 0);
                            if self.Object_isInt(obj2) != 0 && self.Object_isInt(obj3) != 0 && i + 4 < self.Object_arrayGetLength(obj1) {
                                let value_38 = self.Object_arrayGet(obj1, i + 2, obj4, 0);
                                if self.Object_isNum(value_38) != 0 && {
                                    let value_39 = self.Object_arrayGet(obj1, i + 3, obj5, 0);
                                    self.Object_isNum(value_39) != 0
                                } && {
                                    let value_40 = self.Object_arrayGet(obj1, i + 4, obj6, 0);
                                    self.Object_isNum(value_40) != 0
                                } {
                                    if self.external.c.memory.get(this.widths().nExcepsV()) == excepsSize {
                                        excepsSize += 16;
                                        let value_41 = self.greallocn(self.external.c.memory.get(this.widths().excepsV()).cast::<Void>(), excepsSize, 32).cast::<GfxFontCIDWidthExcepV>();
                                        self.external.c.memory.set(this.widths().excepsV(), value_41);
                                    }
                                    let value_42 = self.Object_getInt(obj2) as u32;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).first(), value_42);
                                    let value_43 = self.Object_getInt(obj3) as u32;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).last(), value_43);
                                    let value_44 = self.Object_getNum(obj4) * 0.001;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).height(), value_44);
                                    let value_45 = self.Object_getNum(obj5) * 0.001;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).vx(), value_45);
                                    let value_46 = self.Object_getNum(obj6) * 0.001;
                                    self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).vy(), value_46);
                                    self.external.c.memory.set(this.widths().nExcepsV(), self.external.c.memory.get(this.widths().nExcepsV()) + 1);
                                } else {
                                    self.c_error(1, -1, c!(b"Bad widths (W2) array in Type 0 font"), &[]);
                                }
                                self.Object_free(obj6);
                                self.Object_free(obj5);
                                self.Object_free(obj4);
                                i += 5;
                            } else if self.Object_isInt(obj2) != 0 && self.Object_isArray(obj3) != 0 {
                                if self.external.c.memory.get(this.widths().nExcepsV()) + self.Object_arrayGetLength(obj3) / 3 > excepsSize {
                                    excepsSize = self.external.c.memory.get(this.widths().nExcepsV()) + self.Object_arrayGetLength(obj3) / 3 + 15 & -16;
                                    let value_47 = self.greallocn(self.external.c.memory.get(this.widths().excepsV()).cast::<Void>(), excepsSize, 32).cast::<GfxFontCIDWidthExcepV>();
                                    self.external.c.memory.set(this.widths().excepsV(), value_47);
                                }
                                j = self.Object_getInt(obj2);
                                k = 0;
                                while k + 2 < self.Object_arrayGetLength(obj3) {
                                    let value_48 = self.Object_arrayGet(obj3, k, obj4, 0);
                                    if self.Object_isNum(value_48) != 0 && {
                                        let value_49 = self.Object_arrayGet(obj3, k + 1, obj5, 0);
                                        self.Object_isNum(value_49) != 0
                                    } && {
                                        let value_50 = self.Object_arrayGet(obj3, k + 2, obj6, 0);
                                        self.Object_isNum(value_50) != 0
                                    } {
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).first(), j as u32);
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).last(), j as u32);
                                        let value_51 = self.Object_getNum(obj4) * 0.001;
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).height(), value_51);
                                        let value_52 = self.Object_getNum(obj5) * 0.001;
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).vx(), value_52);
                                        let value_53 = self.Object_getNum(obj6) * 0.001;
                                        self.external.c.memory.set(self.external.c.memory.get(this.widths().excepsV()).at(self.external.c.memory.get(this.widths().nExcepsV())).vy(), value_53);
                                        j += 1;
                                        self.external.c.memory.set(this.widths().nExcepsV(), self.external.c.memory.get(this.widths().nExcepsV()) + 1);
                                    } else {
                                        self.c_error(1, -1, c!(b"Bad widths (W2) array in Type 0 font"), &[]);
                                    }
                                    self.Object_free(obj6);
                                    self.Object_free(obj5);
                                    self.Object_free(obj4);
                                    k += 3;
                                }
                                i += 2;
                            } else {
                                self.c_error(1, -1, c!(b"Bad widths (W2) array in Type 0 font"), &[]);
                                i += 1;
                            }
                            self.Object_free(obj3);
                            self.Object_free(obj2);
                        }
                    }
                    self.Object_free(obj1);
                    self.Object_free(desFontDictObj);
                    self.external.c.memory.set(this.cast::<GfxFont>().ok(), 1);
                    self.external.c.memory.leave(frame);
                    return;
                }
                self.Object_free(obj3);
                self.Object_free(obj2);
            }
            self.Object_free(obj1);
            self.Object_free(desFontDictObj);
        }
        self.c_error(1, -1, c!(b"Failed to parse font object for '{0:t}'"), &[self.external.c.memory.get(this.cast::<GfxFont>().name()).into()]);
        self.external.c.memory.leave(frame);
    }

    fn GfxFont_init(&mut self, this: Ptr<GfxFont>, tagA: Ptr<i8>, idA_from: Ptr<Ref>, nameA: Ptr<GString>, typeA: u32, embFontIDA_from: Ptr<Ref>) {
        let frame = self.external.c.memory.enter();
        let idA = self.external.c.memory.local::<Ref>(1);
        let embFontIDA = self.external.c.memory.local::<Ref>(1);
        self.external.c.memory.copy(idA, idA_from);
        self.external.c.memory.copy(embFontIDA, embFontIDA_from);
        self.external.c.memory.set(this.class(), 35);
        self.external.c.memory.set(this.ok(), 0);
        let value = self.GString_new_2(tagA);
        self.external.c.memory.set(this.tag(), value);
        self.external.c.memory.copy(this.id(), idA);
        self.external.c.memory.set(this.name(), nameA);
        self.external.c.memory.set(this.type_(), typeA);
        self.external.c.memory.copy(this.embFontID(), embFontIDA);
        self.external.c.memory.set(this.embFontName(), Ptr::null());
        self.external.c.memory.set(this.hasToUnicode(), 0);
        self.external.c.memory.leave(frame);
    }

    fn GfxFont_readFontDescriptor(&mut self, this: Ptr<GfxFont>, xref: Ptr<XRef>, fontDict: Ptr<Dict>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let obj4 = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        self.Object_init(obj4);
        let mut t: f64 = 0.0;
        let mut t2: f64 = 0.0;
        let mut i: i32 = 0;
        self.external.c.memory.set(this.flags(), 2);
        let value = self.Dict_lookup(fontDict, c!(b"FontDescriptor"), obj1, 0);
        if self.Object_isDict(value) != 0 {
            let value_2 = self.Object_dictLookup(obj1, c!(b"Flags"), obj2, 0);
            if self.Object_isInt(value_2) != 0 {
                let value_3 = self.Object_getInt(obj2);
                self.external.c.memory.set(this.flags(), value_3);
            }
            self.Object_free(obj2);
            self.Object_dictLookup(obj1, c!(b"FontName"), obj2, 0);
            if self.Object_isName(obj2) != 0 {
                let value_4 = self.Object_getName(obj2);
                let value_5 = self.GString_new_2(value_4);
                self.external.c.memory.set(this.embFontName(), value_5);
            }
            self.Object_free(obj2);
            self.Object_dictLookup(obj1, c!(b"MissingWidth"), obj2, 0);
            if self.Object_isNum(obj2) != 0 {
                let value_6 = self.Object_getNum(obj2);
                self.external.c.memory.set(this.missingWidth(), value_6);
            }
            self.Object_free(obj2);
            self.Object_dictLookup(obj1, c!(b"Ascent"), obj2, 0);
            self.Object_dictLookup(obj1, c!(b"CapHeight"), obj3, 0);
            if self.Object_isNum(obj2) != 0 || self.Object_isNum(obj3) != 0 {
                if self.Object_isNum(obj2) != 0 {
                    t = 0.001 * self.Object_getNum(obj2);
                    if t < 0.0 {
                        t = -t;
                    }
                } else {
                    t = 0.0;
                }
                if self.Object_isNum(obj3) != 0 {
                    t2 = 0.001 * self.Object_getNum(obj3);
                    if t2 < 0.0 {
                        t2 = -t2;
                    }
                } else {
                    t2 = 0.0;
                }
                if t != 0.0 && t < 1.8999999999999999 {
                    self.external.c.memory.set(this.declaredAscent(), t);
                }
                if t2 != 0.0 && (t == 0.0 || t2 < t) {
                    t = t2;
                }
                if t != 0.0 && t < 1.8999999999999999 {
                    self.external.c.memory.set(this.ascent(), t);
                }
            }
            self.Object_free(obj2);
            self.Object_free(obj3);
            self.Object_dictLookup(obj1, c!(b"Descent"), obj2, 0);
            if self.Object_isNum(obj2) != 0 {
                t = 0.001 * self.Object_getNum(obj2);
                if t > 0.0 {
                    t = -t;
                }
                if t != 0.0 && t > -1.8999999999999999 {
                    self.external.c.memory.set(this.descent(), t);
                }
            }
            self.Object_free(obj2);
            let value_7 = self.Object_dictLookup(obj1, c!(b"FontBBox"), obj2, 0);
            if self.Object_isArray(value_7) != 0 {
                i = 0;
                while i < 4 && i < self.Object_arrayGetLength(obj2) {
                    let value_8 = self.Object_arrayGet(obj2, i, obj3, 0);
                    if self.Object_isNum(value_8) != 0 {
                        let value_9 = 0.001 * self.Object_getNum(obj3);
                        self.external.c.memory.set(this.fontBBox().at(i), value_9);
                    }
                    self.Object_free(obj3);
                    i += 1;
                }
            }
            self.Object_free(obj2);
        }
        self.Object_free(obj1);
        self.external.c.memory.leave(frame);
    }

    fn GfxFont_readEmbFontFile(&mut self, this: Ptr<GfxFont>, xref: Ptr<XRef>, len: Ptr<i32>) -> Ptr<i8> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let mut buf: Ptr<i8> = Ptr::null();
        self.Object_init(obj1);
        self.Object_init(obj2);
        let mut str: Ptr<Stream> = Ptr::null();
        let mut size: i32 = 0;
        let mut n: i32 = 0;
        self.Object_initRef(obj1, self.external.c.memory.get(this.embFontID().num()), self.external.c.memory.get(this.embFontID().gen_()));
        self.Object_fetch(obj1, xref, obj2, 0);
        if self.Object_isStream(obj2) == 0 {
            self.c_error(1, -1, c!(b"Embedded font file is not a stream"), &[]);
            self.Object_free(obj2);
            self.Object_free(obj1);
            self.external.c.memory.set(this.embFontID().num(), -1);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        str = self.Object_getStream(obj2);
        size = 4096;
        buf = self.gmalloc(size).cast::<i8>();
        self.external.c.memory.set(len, 0);
        self.Stream_reset_virtual(str);
        'repeat: loop {
            if self.external.c.memory.get(len) > size - 4096 {
                if size > 1073741823 {
                    self.c_error(1, -1, c!(b"Embedded font file is too large"), &[]);
                    break 'repeat;
                }
                size *= 2;
                buf = self.grealloc(buf.cast::<Void>(), size).cast::<i8>();
            }
            n = self.Stream_getBlock_virtual(str, buf.at(self.external.c.memory.get(len)), 4096);
            self.external.c.memory.set(len, self.external.c.memory.get(len) + n);
            if n != 4096 {
                break;
            }
        }
        self.Stream_close_virtual(str);
        self.Object_free(obj2);
        self.Object_free(obj1);
        let result_2 = buf;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn GfxFont_readToUnicodeCMap(&mut self, this: Ptr<GfxFont>, fontDict: Ptr<Dict>, nBits: i32, mut ctu: Ptr<CharCodeToUnicode>) -> Ptr<CharCodeToUnicode> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let buf2 = self.external.c.memory.local::<i8>(4096);
        let mut buf: Ptr<GString> = Ptr::null();
        self.Object_init(obj1);
        let mut n: i32 = 0;
        let value = self.Dict_lookup(fontDict, c!(b"ToUnicode"), obj1, 0);
        if self.Object_isStream(value) == 0 {
            self.Object_free(obj1);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        buf = self.GString_new();
        self.Object_streamReset(obj1);
        while {
            n = self.Object_streamGetBlock(obj1, buf2, 4096);
            n > 0
        } {
            self.GString_append_4(buf, buf2, n);
        }
        self.Object_streamClose(obj1);
        self.Object_free(obj1);
        if !ctu.is_null() {
            self.CharCodeToUnicode_mergeCMap(ctu, buf, nBits);
        } else {
            ctu = self.CharCodeToUnicode_parseCMap(buf, nBits);
        }
        self.GString_delete(buf);
        self.external.c.memory.set(this.hasToUnicode(), 1);
        let result_2 = ctu;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn GfxCIDFont_readTrueTypeUnicodeMapping(&mut self, this: Ptr<GfxCIDFont>, xref: Ptr<XRef>) {
        let frame = self.external.c.memory.enter();
        let bufLen = self.external.c.memory.local::<i32>(1);
        let mut buf: Ptr<i8> = Ptr::null();
        let mut ff: Ptr<FoFiTrueType> = Ptr::null();
        let mut gidToUnicode: Ptr<u32> = Ptr::null();
        let mut codeToUnicode: Ptr<u32> = Ptr::null();
        let mut u: u32 = 0;
        let mut cmapPlatform: i32 = 0;
        let mut cmapEncoding: i32 = 0;
        let mut unicodeCmap: i32 = 0;
        let mut nGlyphs: i32 = 0;
        let mut nMappings: i32 = 0;
        let mut gid: i32 = 0;
        let mut i: i32 = 0;
        'err0: {
            if self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 != 10 && self.external.c.memory.get(this.cast::<GfxFont>().type_()) as i32 == 11 || self.external.c.memory.get(this.cast::<GfxFont>().embFontID().num()) < 0 || self.external.c.memory.get(this.hasKnownCollection()) != 0 {
                break 'err0;
            }
            buf = self.GfxFont_readEmbFontFile(this.cast::<GfxFont>(), xref, bufLen);
            if buf.is_null() {
                break 'err0;
            }
            'err1: {
                ff = self.FoFiTrueType_make(buf, self.external.c.memory.get(bufLen), 0, 0);
                if ff.is_null() {
                    break 'err1;
                }
                unicodeCmap = -1;
                i = 0;
                'repeat: while i < self.FoFiTrueType_getNumCmaps(ff) {
                    cmapPlatform = self.FoFiTrueType_getCmapPlatform(ff, i);
                    cmapEncoding = self.FoFiTrueType_getCmapEncoding(ff, i);
                    if cmapPlatform == 3 && cmapEncoding == 1 || cmapPlatform == 0 && cmapEncoding <= 4 {
                        unicodeCmap = i;
                        break 'repeat;
                    }
                    i += 1;
                }
                'err2: {
                    if unicodeCmap < 0 {
                        break 'err2;
                    }
                    nGlyphs = self.FoFiTrueType_getNumGlyphs(ff);
                    gidToUnicode = self.gmallocn(nGlyphs, 4).cast::<u32>();
                    self.external.c.memory.memset(gidToUnicode.cast::<Void>(), 0, (nGlyphs as u64).wrapping_mul(4));
                    nMappings = 0;
                    u = 1;
                    while u <= 65535 {
                        gid = self.FoFiTrueType_mapCodeToGID(ff, unicodeCmap, u as i32);
                        if gid > 0 && gid < nGlyphs {
                            self.external.c.memory.set(gidToUnicode.at(gid), u);
                            nMappings += 1;
                        }
                        u = u.wrapping_add(1);
                    }
                    'err3: {
                        if nMappings == 0 {
                            break 'err3;
                        }
                        codeToUnicode = self.gmallocn(65536, 4).cast::<u32>();
                        self.external.c.memory.memset(codeToUnicode.cast::<Void>(), 0, 262144);
                        i = 0;
                        while i <= 65535 {
                            if !self.external.c.memory.get(this.cidToGID()).is_null() && i < self.external.c.memory.get(this.cidToGIDLen()) {
                                gid = self.external.c.memory.get(self.external.c.memory.get(this.cidToGID()).at(i));
                            } else {
                                gid = i;
                            }
                            if gid < nGlyphs && self.external.c.memory.get(gidToUnicode.at(gid)) > 0 {
                                self.external.c.memory.set(codeToUnicode.at(i), self.external.c.memory.get(gidToUnicode.at(gid)));
                            }
                            i += 1;
                        }
                        let value = self.CharCodeToUnicode_make16BitToUnicode(codeToUnicode);
                        self.external.c.memory.set(this.ctu(), value);
                        self.gfree(codeToUnicode.cast::<Void>());
                    }
                    self.gfree(gidToUnicode.cast::<Void>());
                }
                self.FoFiTrueType_delete(ff);
            }
            self.gfree(buf.cast::<Void>());
        }
        self.external.c.memory.leave(frame);
    }
}
