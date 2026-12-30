//! From `Page`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Page_new_2(&mut self, docA: Ptr<PDFDoc>, numA: i32) -> Ptr<Page> {
        let made: Ptr<Page> = self.external.c.memory.malloc(88).cast::<Page>();
        self.Page_init_2(made, docA, numA);
        made
    }

    pub(crate) fn PageAttrs_new(&mut self, attrs: Ptr<PageAttrs>, dict: Ptr<Dict>, xref: Ptr<XRef>) -> Ptr<PageAttrs> {
        let made: Ptr<PageAttrs> = self.external.c.memory.malloc(296).cast::<PageAttrs>();
        self.PageAttrs_init(made, attrs, dict, xref);
        made
    }

    pub(crate) fn Page_new(&mut self, docA: Ptr<PDFDoc>, numA: i32, pageDict: Ptr<Dict>, attrsA: Ptr<PageAttrs>) -> Ptr<Page> {
        let made: Ptr<Page> = self.external.c.memory.malloc(88).cast::<Page>();
        self.Page_init(made, docA, numA, pageDict, attrsA);
        made
    }

    fn Page_init_2(&mut self, this: Ptr<Page>, docA: Ptr<PDFDoc>, numA: i32) {
        self.Object_init(this.annots());
        self.Object_init(this.contents());
        self.Object_init(this.thumbnail());
        self.external.c.memory.set(this.doc(), docA);
        let value = self.PDFDoc_getXRef(self.external.c.memory.get(this.doc()));
        self.external.c.memory.set(this.xref(), value);
        self.external.c.memory.set(this.num(), numA);
        let value_2 = self.PageAttrs_new_2();
        self.external.c.memory.set(this.attrs(), value_2);
        self.Object_initNull(this.annots());
        self.Object_initNull(this.contents());
        self.Object_initNull(this.thumbnail());
        self.external.c.memory.set(this.ok(), 1);
    }

    fn PageAttrs_init(&mut self, this: Ptr<PageAttrs>, attrs: Ptr<PageAttrs>, dict: Ptr<Dict>, xref: Ptr<XRef>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let childResDictObj = self.external.c.memory.local::<Object>(1);
        let subdictObj1 = self.external.c.memory.local::<Object>(1);
        let subdictObj2 = self.external.c.memory.local::<Object>(1);
        let subdictObj1_2 = self.external.c.memory.local::<Object>(1);
        let subdictObj2_2 = self.external.c.memory.local::<Object>(1);
        self.PDFRectangle_init(this.mediaBox());
        self.PDFRectangle_init(this.cropBox());
        self.PDFRectangle_init(this.bleedBox());
        self.PDFRectangle_init(this.trimBox());
        self.PDFRectangle_init(this.artBox());
        self.Object_init(this.lastModified());
        self.Object_init(this.boxColorInfo());
        self.Object_init(this.group());
        self.Object_init(this.metadata());
        self.Object_init(this.pieceInfo());
        self.Object_init(this.separationInfo());
        self.Object_init(this.resources());
        self.Object_init(obj1);
        if !attrs.is_null() {
            self.external.c.memory.copy(this.mediaBox(), attrs.mediaBox());
            self.external.c.memory.copy(this.cropBox(), attrs.cropBox());
            self.external.c.memory.set(this.haveCropBox(), self.external.c.memory.get(attrs.haveCropBox()));
            self.external.c.memory.set(this.rotate(), self.external.c.memory.get(attrs.rotate()));
        } else {
            self.external.c.memory.set(this.mediaBox().x1(), 0.0);
            self.external.c.memory.set(this.mediaBox().y1(), 0.0);
            self.external.c.memory.set(this.mediaBox().x2(), 612.0);
            self.external.c.memory.set(this.mediaBox().y2(), 792.0);
            let value = 0.0;
            self.external.c.memory.set(this.cropBox().y2(), value);
            let value_2 = value;
            self.external.c.memory.set(this.cropBox().x2(), value_2);
            let value_3 = value_2;
            self.external.c.memory.set(this.cropBox().y1(), value_3);
            self.external.c.memory.set(this.cropBox().x1(), value_3);
            self.external.c.memory.set(this.haveCropBox(), 0);
            self.external.c.memory.set(this.rotate(), 0);
        }
        self.PageAttrs_readBox(this, dict, c!(b"MediaBox"), this.mediaBox());
        if self.PageAttrs_readBox(this, dict, c!(b"CropBox"), this.cropBox()) != 0 {
            self.external.c.memory.set(this.haveCropBox(), 1);
        }
        if self.external.c.memory.get(this.haveCropBox()) == 0 {
            self.external.c.memory.copy(this.cropBox(), this.mediaBox());
        }
        self.external.c.memory.copy(this.bleedBox(), this.cropBox());
        self.PageAttrs_readBox(this, dict, c!(b"BleedBox"), this.bleedBox());
        self.external.c.memory.copy(this.trimBox(), this.cropBox());
        self.PageAttrs_readBox(this, dict, c!(b"TrimBox"), this.trimBox());
        self.external.c.memory.copy(this.artBox(), this.cropBox());
        self.PageAttrs_readBox(this, dict, c!(b"ArtBox"), this.artBox());
        self.Dict_lookup(dict, c!(b"Rotate"), obj1, 0);
        if self.Object_isInt(obj1) != 0 {
            let value_4 = self.Object_getInt(obj1);
            self.external.c.memory.set(this.rotate(), value_4);
        }
        self.Object_free(obj1);
        while self.external.c.memory.get(this.rotate()) < 0 {
            self.external.c.memory.set(this.rotate(), self.external.c.memory.get(this.rotate()) + 360);
        }
        while self.external.c.memory.get(this.rotate()) >= 360 {
            self.external.c.memory.set(this.rotate(), self.external.c.memory.get(this.rotate()) - 360);
        }
        self.Dict_lookup(dict, c!(b"LastModified"), this.lastModified(), 0);
        self.Dict_lookup(dict, c!(b"BoxColorInfo"), this.boxColorInfo(), 0);
        self.Dict_lookup(dict, c!(b"Group"), this.group(), 0);
        self.Dict_lookup(dict, c!(b"Metadata"), this.metadata(), 0);
        self.Dict_lookup(dict, c!(b"PieceInfo"), this.pieceInfo(), 0);
        self.Dict_lookup(dict, c!(b"SeparationInfo"), this.separationInfo(), 0);
        let value_5 = self.Dict_lookup(dict, c!(b"UserUnit"), obj1, 0);
        if self.Object_isNum(value_5) != 0 {
            let value_6 = self.Object_getNum(obj1);
            self.external.c.memory.set(this.userUnit(), value_6);
            if self.external.c.memory.get(this.userUnit()) < 1.0 {
                self.external.c.memory.set(this.userUnit(), 1.0);
            }
        } else {
            self.external.c.memory.set(this.userUnit(), 1.0);
        }
        self.Object_free(obj1);
        self.Object_init(childResDictObj);
        self.Dict_lookup(dict, c!(b"Resources"), childResDictObj, 0);
        if !attrs.is_null() && self.Object_isDict(attrs.resources()) != 0 && self.Object_isDict(childResDictObj) != 0 {
            self.Object_initDict(this.resources(), xref);
            let resDict: Ptr<Dict> = self.Object_getDict(this.resources());
            let parentResDict: Ptr<Dict> = self.Object_getDict(attrs.resources());
            let mut i: i32 = 0;
            while i < self.Dict_getLength(parentResDict) {
                let resType: Ptr<i8> = self.Dict_getKey(parentResDict, i);
                self.Object_init(subdictObj1);
                let value_7 = self.Dict_getVal(parentResDict, i, subdictObj1);
                if self.Object_isDict(value_7) != 0 {
                    let subdict1: Ptr<Dict> = self.Object_getDict(subdictObj1);
                    self.Object_init(subdictObj2);
                    self.Object_initDict(subdictObj2, xref);
                    let subdict2: Ptr<Dict> = self.Object_getDict(subdictObj2);
                    let mut j: i32 = 0;
                    while j < self.Dict_getLength(subdict1) {
                        self.Dict_getValNF(subdict1, j, obj1);
                        let value_8 = self.Dict_getKey(subdict1, j);
                        let value_9 = self.copyString(value_8);
                        self.Dict_add(subdict2, value_9, obj1);
                        j += 1;
                    }
                    let value_10 = self.copyString(resType);
                    self.Dict_add(resDict, value_10, subdictObj2);
                }
                self.Object_free(subdictObj1);
                i += 1;
            }
            let childResDict: Ptr<Dict> = self.Object_getDict(childResDictObj);
            let mut i: i32 = 0;
            while i < self.Dict_getLength(childResDict) {
                let resType: Ptr<i8> = self.Dict_getKey(childResDict, i);
                self.Object_init(subdictObj1_2);
                let value_11 = self.Dict_getVal(childResDict, i, subdictObj1_2);
                if self.Object_isDict(value_11) != 0 {
                    self.Object_init(subdictObj2_2);
                    let value_12 = self.Dict_lookup(resDict, resType, subdictObj2_2, 0);
                    if self.Object_isDict(value_12) != 0 {
                        let subdict1: Ptr<Dict> = self.Object_getDict(subdictObj1_2);
                        let subdict2: Ptr<Dict> = self.Object_getDict(subdictObj2_2);
                        let mut j: i32 = 0;
                        while j < self.Dict_getLength(subdict1) {
                            self.Dict_getValNF(subdict1, j, obj1);
                            let value_13 = self.Dict_getKey(subdict1, j);
                            let value_14 = self.copyString(value_13);
                            self.Dict_add(subdict2, value_14, obj1);
                            j += 1;
                        }
                        self.Object_free(subdictObj2_2);
                    } else {
                        self.Object_free(subdictObj2_2);
                        let value_15 = self.copyString(resType);
                        let value_16 = self.Object_copy(subdictObj1_2, subdictObj2_2);
                        self.Dict_add(resDict, value_15, value_16);
                    }
                }
                self.Object_free(subdictObj1_2);
                i += 1;
            }
        } else if !attrs.is_null() && self.Object_isDict(attrs.resources()) != 0 {
            self.Object_copy(attrs.resources(), this.resources());
        } else if self.Object_isDict(childResDictObj) != 0 {
            self.Object_copy(childResDictObj, this.resources());
        } else {
            self.Object_initNull(this.resources());
        }
        self.Object_free(childResDictObj);
        self.external.c.memory.leave(frame);
    }

    fn Page_init(&mut self, this: Ptr<Page>, docA: Ptr<PDFDoc>, numA: i32, pageDict: Ptr<Dict>, attrsA: Ptr<PageAttrs>) {
        self.Object_init(this.annots());
        self.Object_init(this.contents());
        self.Object_init(this.thumbnail());
        self.external.c.memory.set(this.ok(), 1);
        self.external.c.memory.set(this.doc(), docA);
        let value = self.PDFDoc_getXRef(self.external.c.memory.get(this.doc()));
        self.external.c.memory.set(this.xref(), value);
        self.external.c.memory.set(this.num(), numA);
        self.external.c.memory.set(this.attrs(), attrsA);
        self.PageAttrs_clipBoxes(self.external.c.memory.get(this.attrs()));
        self.Dict_lookupNF(pageDict, c!(b"Annots"), this.annots());
        'err1: {
            'err2: {
                if !(self.Object_isRef(this.annots()) != 0 || self.Object_isArray(this.annots()) != 0 || self.Object_isNull(this.annots()) != 0) {
                    let value_2 = self.Object_getTypeName(this.annots());
                    self.c_error(1, -1, c!(b"Page annotations object (page {0:d}) is wrong type ({1:s})"), &[self.external.c.memory.get(this.num()).into(), value_2.into()]);
                    self.Object_free(this.annots());
                    break 'err2;
                }
                self.Dict_lookupNF(pageDict, c!(b"Contents"), this.contents());
                if !(self.Object_isRef(this.contents()) != 0 || self.Object_isArray(this.contents()) != 0 || self.Object_isNull(this.contents()) != 0) {
                    let value_3 = self.Object_getTypeName(this.contents());
                    self.c_error(1, -1, c!(b"Page contents object (page {0:d}) is wrong type ({1:s})"), &[self.external.c.memory.get(this.num()).into(), value_3.into()]);
                    self.Object_free(this.contents());
                    break 'err1;
                }
                self.Dict_lookupNF(pageDict, c!(b"Thumb"), this.thumbnail());
                if self.Object_isRef(this.thumbnail()) == 0 {
                    if self.Object_isNull(this.thumbnail()) == 0 {
                        self.Object_free(this.thumbnail());
                        self.Object_initNull(this.thumbnail());
                    }
                }
                return;
            }
            self.Object_initNull(this.annots());
        }
        self.Object_initNull(this.contents());
        self.Object_initNull(this.thumbnail());
        self.external.c.memory.set(this.ok(), 0);
    }

    pub(crate) fn Page_drop(&mut self, this: Ptr<Page>) {
        self.PageAttrs_delete(self.external.c.memory.get(this.attrs()));
        self.Object_free(this.annots());
        self.Object_free(this.contents());
        self.Object_free(this.thumbnail());
    }

    fn PageAttrs_new_2(&mut self) -> Ptr<PageAttrs> {
        let made: Ptr<PageAttrs> = self.external.c.memory.malloc(296).cast::<PageAttrs>();
        self.PageAttrs_init_2(made);
        made
    }

    fn PageAttrs_readBox(&mut self, this: Ptr<PageAttrs>, dict: Ptr<Dict>, key: Ptr<i8>, box_: Ptr<PDFRectangle>) -> i32 {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<PDFRectangle>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.PDFRectangle_init(tmp);
        let mut t: f64 = 0.0;
        self.Object_init(obj1);
        self.Object_init(obj2);
        let mut ok: i32 = 0;
        self.Dict_lookup(dict, key, obj1, 0);
        if self.Object_isArray(obj1) != 0 && self.Object_arrayGetLength(obj1) == 4 {
            ok = 1;
            self.Object_arrayGet(obj1, 0, obj2, 0);
            if self.Object_isNum(obj2) != 0 {
                let value = self.Object_getNum(obj2);
                self.external.c.memory.set(tmp.x1(), value);
            } else {
                ok = 0;
            }
            self.Object_free(obj2);
            self.Object_arrayGet(obj1, 1, obj2, 0);
            if self.Object_isNum(obj2) != 0 {
                let value_2 = self.Object_getNum(obj2);
                self.external.c.memory.set(tmp.y1(), value_2);
            } else {
                ok = 0;
            }
            self.Object_free(obj2);
            self.Object_arrayGet(obj1, 2, obj2, 0);
            if self.Object_isNum(obj2) != 0 {
                let value_3 = self.Object_getNum(obj2);
                self.external.c.memory.set(tmp.x2(), value_3);
            } else {
                ok = 0;
            }
            self.Object_free(obj2);
            self.Object_arrayGet(obj1, 3, obj2, 0);
            if self.Object_isNum(obj2) != 0 {
                let value_4 = self.Object_getNum(obj2);
                self.external.c.memory.set(tmp.y2(), value_4);
            } else {
                ok = 0;
            }
            self.Object_free(obj2);
            if ok != 0 {
                if self.external.c.memory.get(tmp.x1()) > self.external.c.memory.get(tmp.x2()) {
                    t = self.external.c.memory.get(tmp.x1());
                    self.external.c.memory.set(tmp.x1(), self.external.c.memory.get(tmp.x2()));
                    self.external.c.memory.set(tmp.x2(), t);
                }
                if self.external.c.memory.get(tmp.y1()) > self.external.c.memory.get(tmp.y2()) {
                    t = self.external.c.memory.get(tmp.y1());
                    self.external.c.memory.set(tmp.y1(), self.external.c.memory.get(tmp.y2()));
                    self.external.c.memory.set(tmp.y2(), t);
                }
                self.external.c.memory.copy(box_, tmp);
            }
        } else {
            ok = 0;
        }
        self.Object_free(obj1);
        let result = ok;
        self.external.c.memory.leave(frame);
        result
    }

    fn PageAttrs_clipBoxes(&mut self, this: Ptr<PageAttrs>) {
        self.PDFRectangle_clipTo(this.cropBox(), this.mediaBox());
        self.PDFRectangle_clipTo(this.bleedBox(), this.mediaBox());
        self.PDFRectangle_clipTo(this.trimBox(), this.mediaBox());
        self.PDFRectangle_clipTo(this.artBox(), this.mediaBox());
    }

    fn PageAttrs_init_2(&mut self, this: Ptr<PageAttrs>) {
        self.PDFRectangle_init(this.mediaBox());
        self.PDFRectangle_init(this.cropBox());
        self.PDFRectangle_init(this.bleedBox());
        self.PDFRectangle_init(this.trimBox());
        self.PDFRectangle_init(this.artBox());
        self.Object_init(this.lastModified());
        self.Object_init(this.boxColorInfo());
        self.Object_init(this.group());
        self.Object_init(this.metadata());
        self.Object_init(this.pieceInfo());
        self.Object_init(this.separationInfo());
        self.Object_init(this.resources());
        let value = 0.0;
        self.external.c.memory.set(this.mediaBox().y1(), value);
        self.external.c.memory.set(this.mediaBox().x1(), value);
        let value_2 = 50.0;
        self.external.c.memory.set(this.mediaBox().y2(), value_2);
        self.external.c.memory.set(this.mediaBox().x2(), value_2);
        self.external.c.memory.copy(this.cropBox(), this.mediaBox());
        self.external.c.memory.set(this.haveCropBox(), 0);
        self.external.c.memory.copy(this.bleedBox(), this.cropBox());
        self.external.c.memory.copy(this.trimBox(), this.cropBox());
        self.external.c.memory.copy(this.artBox(), this.cropBox());
        self.external.c.memory.set(this.rotate(), 0);
        self.Object_initNull(this.lastModified());
        self.Object_initNull(this.boxColorInfo());
        self.Object_initNull(this.group());
        self.Object_initNull(this.metadata());
        self.Object_initNull(this.pieceInfo());
        self.Object_initNull(this.separationInfo());
        self.external.c.memory.set(this.userUnit(), 1.0);
        self.Object_initNull(this.resources());
    }

    fn PDFRectangle_clipTo(&mut self, this: Ptr<PDFRectangle>, rect: Ptr<PDFRectangle>) {
        if self.external.c.memory.get(this.x1()) < self.external.c.memory.get(rect.x1()) {
            self.external.c.memory.set(this.x1(), self.external.c.memory.get(rect.x1()));
        } else if self.external.c.memory.get(this.x1()) > self.external.c.memory.get(rect.x2()) {
            self.external.c.memory.set(this.x1(), self.external.c.memory.get(rect.x2()));
        }
        if self.external.c.memory.get(this.x2()) < self.external.c.memory.get(rect.x1()) {
            self.external.c.memory.set(this.x2(), self.external.c.memory.get(rect.x1()));
        } else if self.external.c.memory.get(this.x2()) > self.external.c.memory.get(rect.x2()) {
            self.external.c.memory.set(this.x2(), self.external.c.memory.get(rect.x2()));
        }
        if self.external.c.memory.get(this.y1()) < self.external.c.memory.get(rect.y1()) {
            self.external.c.memory.set(this.y1(), self.external.c.memory.get(rect.y1()));
        } else if self.external.c.memory.get(this.y1()) > self.external.c.memory.get(rect.y2()) {
            self.external.c.memory.set(this.y1(), self.external.c.memory.get(rect.y2()));
        }
        if self.external.c.memory.get(this.y2()) < self.external.c.memory.get(rect.y1()) {
            self.external.c.memory.set(this.y2(), self.external.c.memory.get(rect.y1()));
        } else if self.external.c.memory.get(this.y2()) > self.external.c.memory.get(rect.y2()) {
            self.external.c.memory.set(this.y2(), self.external.c.memory.get(rect.y2()));
        }
    }

    pub(crate) fn PageAttrs_drop(&mut self, this: Ptr<PageAttrs>) {
        self.Object_free(this.lastModified());
        self.Object_free(this.boxColorInfo());
        self.Object_free(this.group());
        self.Object_free(this.metadata());
        self.Object_free(this.pieceInfo());
        self.Object_free(this.separationInfo());
        self.Object_free(this.resources());
    }
}
