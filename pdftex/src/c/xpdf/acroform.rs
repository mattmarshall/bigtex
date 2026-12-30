//! From `AcroForm`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn OptionalContent_delete(&mut self, object: Ptr<OptionalContent>) {
        if !object.is_null() {
            self.OptionalContent_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Lexer_getPos(&mut self, this: Ptr<Lexer>) -> i64 {
        if self.Object_isNone(this.curStr()) != 0 { -1 } else { self.Object_streamGetPos(this.curStr()) }
    }

    pub(crate) fn Lexer_skipChar(&mut self, this: Ptr<Lexer>) {
        self.Lexer_getChar(this);
    }

    pub(crate) fn Lexer_getStream(&mut self, this: Ptr<Lexer>) -> Ptr<Stream> {
        if self.Object_isNone(this.curStr()) != 0 { Ptr::null() } else { self.Object_getStream(this.curStr()) }
    }

    pub(crate) fn Lexer_setPos(&mut self, this: Ptr<Lexer>, pos: i64, dir: i32) {
        if self.Object_isNone(this.curStr()) == 0 {
            self.Object_streamSetPos(this.curStr(), pos, dir);
        }
    }

    pub(crate) fn Lexer_delete(&mut self, object: Ptr<Lexer>) {
        if !object.is_null() {
            self.Lexer_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn OptionalContentGroup_delete(&mut self, object: Ptr<OptionalContentGroup>) {
        if !object.is_null() {
            self.OptionalContentGroup_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn OCDisplayNode_delete(&mut self, object: Ptr<OCDisplayNode>) {
        if !object.is_null() {
            self.OCDisplayNode_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn AcroForm_delete(&mut self, object: Ptr<AcroForm>) {
        if !object.is_null() {
            self.AcroForm_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn AcroForm_drop(&mut self, this: Ptr<AcroForm>) {
        self.Object_free(this.acroFormObj());
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.annotPages());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value = self.GList_get(_list, _i).cast::<AcroFormAnnotPage>().cast::<Void>();
                    self.external.c.memory.free(value);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.fields());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value_2 = self.GList_get(_list, _i).cast::<AcroFormField>();
                    self.AcroFormField_delete(value_2);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        self.XFAScanner_delete(self.external.c.memory.get(this.xfaScanner()));
    }

    pub(crate) fn OptionalContentGroup_setInViewUsageAppDict(&mut self, this: Ptr<OptionalContentGroup>) {
        self.external.c.memory.set(this.inViewUsageAppDict(), 1);
    }

    pub(crate) fn OptionalContentGroup_setState(&mut self, this: Ptr<OptionalContentGroup>, stateA: i32) {
        self.external.c.memory.set(this.state(), stateA);
    }

    pub(crate) fn OptionalContentGroup_getInViewUsageAppDict(&mut self, this: Ptr<OptionalContentGroup>) -> i32 {
        self.external.c.memory.get(this.inViewUsageAppDict())
    }

    pub(crate) fn OptionalContentGroup_getViewState(&mut self, this: Ptr<OptionalContentGroup>) -> u32 {
        self.external.c.memory.get(this.viewState())
    }

    pub(crate) fn TextString_delete(&mut self, object: Ptr<TextString>) {
        if !object.is_null() {
            self.TextString_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn AcroFormField_delete(&mut self, object: Ptr<AcroFormField>) {
        if !object.is_null() {
            self.AcroFormField_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn XFAScanner_delete(&mut self, object: Ptr<XFAScanner>) {
        if !object.is_null() {
            self.XFAScanner_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn AcroForm_load(&mut self, docA: Ptr<PDFDoc>, catalog: Ptr<Catalog>, acroFormObjA: Ptr<Object>) -> Ptr<AcroForm> {
        let frame = self.external.c.memory.enter();
        let acroFormObj2 = self.external.c.memory.local::<Object>(1);
        let xfaObj = self.external.c.memory.local::<Object>(1);
        let fieldsObj = self.external.c.memory.local::<Object>(1);
        let annotsObj = self.external.c.memory.local::<Object>(1);
        let annotRef = self.external.c.memory.local::<Object>(1);
        let annotObj = self.external.c.memory.local::<Object>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.Object_init(acroFormObj2);
        let mut acroForm: Ptr<AcroForm> = Ptr::null();
        let mut field: Ptr<AcroFormField> = Ptr::null();
        self.Object_init(xfaObj);
        self.Object_init(fieldsObj);
        self.Object_init(annotsObj);
        self.Object_init(annotRef);
        self.Object_init(annotObj);
        self.Object_init(obj1);
        self.Object_init(obj2);
        let mut pageNum: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if self.Object_isDict(acroFormObjA) != 0 {
            acroForm = self.AcroForm_new(docA, acroFormObjA);
            if self.GlobalParams_getEnableXFA(self.external.c.globalParams) != 0 {
                let value = self.Object_dictLookup(acroFormObjA, c!(b"XFA"), xfaObj, 0);
                if self.Object_isNull(value) == 0 {
                    let value_2 = self.XFAScanner_load(xfaObj);
                    self.external.c.memory.set(acroForm.xfaScanner(), value_2);
                    if self.Catalog_getNeedsRendering(catalog) == 0 {
                        self.external.c.memory.set(acroForm.isStaticXFA(), 1);
                    }
                }
                self.Object_free(xfaObj);
            }
            let value_3 = self.Object_dictLookup(acroFormObjA, c!(b"NeedAppearances"), obj1, 0);
            if self.Object_isBool(value_3) != 0 {
                let value_4 = self.Object_getBool(obj1);
                self.external.c.memory.set(acroForm.needAppearances(), value_4);
            }
            self.Object_free(obj1);
            self.AcroForm_buildAnnotPageList(acroForm, catalog);
            let value_5 = self.Object_dictLookup(acroFormObjA, c!(b"Fields"), obj1, 0);
            if self.Object_isArray(value_5) == 0 {
                if self.Object_isNull(obj1) == 0 {
                    self.c_error(1, -1, c!(b"AcroForm Fields entry is wrong type"), &[]);
                }
                self.Object_free(obj1);
                self.AcroForm_delete(acroForm);
                let result = Ptr::null();
                self.external.c.memory.leave(frame);
                return result;
            }
            i = 0;
            while i < self.Object_arrayGetLength(obj1) {
                self.Object_arrayGetNF(obj1, i, obj2);
                self.AcroForm_scanField(acroForm, obj2);
                self.Object_free(obj2);
                i += 1;
            }
            self.Object_free(obj1);
            pageNum = 1;
            while pageNum <= self.Catalog_getNumPages(catalog) {
                let value_6 = self.Catalog_getPage(catalog, pageNum);
                let value_7 = self.Page_getAnnots(value_6, annotsObj);
                if self.Object_isArray(value_7) != 0 {
                    i = 0;
                    while i < self.Object_arrayGetLength(annotsObj) {
                        let value_8 = self.Object_arrayGetNF(annotsObj, i, annotRef);
                        if self.Object_isRef(value_8) != 0 {
                            j = 0;
                            'repeat: while j < self.GList_getLength(self.external.c.memory.get(acroForm.fields())) {
                                field = self.GList_get(self.external.c.memory.get(acroForm.fields()), j).cast::<AcroFormField>();
                                if self.Object_isRef(field.fieldRef()) != 0 {
                                    if self.Object_getRefNum(field.fieldRef()) == self.Object_getRefNum(annotRef) && self.Object_getRefGen(field.fieldRef()) == self.Object_getRefGen(annotRef) {
                                        break 'repeat;
                                    }
                                }
                                j += 1;
                            }
                            if j == self.GList_getLength(self.external.c.memory.get(acroForm.fields())) {
                                let value_9 = self.PDFDoc_getXRef(self.external.c.memory.get(acroForm.doc()));
                                self.Object_fetch(annotRef, value_9, annotObj, 0);
                                if self.Object_isDict(annotObj) != 0 {
                                    let value_10 = self.Object_dictLookup(annotObj, c!(b"Subtype"), obj1, 0);
                                    if self.Object_isName_2(value_10, c!(b"Widget")) != 0 {
                                        self.AcroForm_scanField(acroForm, annotRef);
                                    }
                                    self.Object_free(obj1);
                                }
                                self.Object_free(annotObj);
                            }
                        }
                        self.Object_free(annotRef);
                        i += 1;
                    }
                }
                self.Object_free(annotsObj);
                pageNum += 1;
            }
        } else {
            let value_11 = self.PDFDoc_getXRef(docA);
            self.Object_initDict(acroFormObj2, value_11);
            acroForm = self.AcroForm_new(docA, acroFormObj2);
            self.Object_free(acroFormObj2);
            self.AcroForm_buildAnnotPageList(acroForm, catalog);
            pageNum = 1;
            while pageNum <= self.Catalog_getNumPages(catalog) {
                let value_12 = self.Catalog_getPage(catalog, pageNum);
                let value_13 = self.Page_getAnnots(value_12, annotsObj);
                if self.Object_isArray(value_13) != 0 {
                    i = 0;
                    while i < self.Object_arrayGetLength(annotsObj) {
                        let value_14 = self.Object_arrayGetNF(annotsObj, i, annotRef);
                        if self.Object_isRef(value_14) != 0 {
                            let value_15 = self.PDFDoc_getXRef(self.external.c.memory.get(acroForm.doc()));
                            self.Object_fetch(annotRef, value_15, annotObj, 0);
                            if self.Object_isDict(annotObj) != 0 {
                                let value_16 = self.Object_dictLookup(annotObj, c!(b"Subtype"), obj1, 0);
                                if self.Object_isName_2(value_16, c!(b"Widget")) != 0 {
                                    self.AcroForm_scanField(acroForm, annotRef);
                                }
                                self.Object_free(obj1);
                            }
                            self.Object_free(annotObj);
                        }
                        self.Object_free(annotRef);
                        i += 1;
                    }
                }
                self.Object_free(annotsObj);
                pageNum += 1;
            }
            if self.GList_getLength(self.external.c.memory.get(acroForm.fields())) == 0 {
                self.AcroForm_delete(acroForm);
                acroForm = Ptr::null();
            }
        }
        let result_2 = acroForm;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn AcroFormField_drop(&mut self, this: Ptr<AcroFormField>) {
        self.Object_free(this.fieldRef());
        self.Object_free(this.fieldObj());
        self.TextString_delete(self.external.c.memory.get(this.name()));
    }

    fn AcroForm_new(&mut self, docA: Ptr<PDFDoc>, acroFormObjA: Ptr<Object>) -> Ptr<AcroForm> {
        let made: Ptr<AcroForm> = self.external.c.memory.malloc(64).cast::<AcroForm>();
        self.AcroForm_init(made, docA, acroFormObjA);
        made
    }

    fn AcroForm_buildAnnotPageList(&mut self, this: Ptr<AcroForm>, catalog: Ptr<Catalog>) {
        let frame = self.external.c.memory.enter();
        let annotsObj = self.external.c.memory.local::<Object>(1);
        let annotObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(annotsObj);
        self.Object_init(annotObj);
        let mut pageNum: i32 = 0;
        let mut i: i32 = 0;
        pageNum = 1;
        while pageNum <= self.Catalog_getNumPages(catalog) {
            let value = self.Catalog_getPage(catalog, pageNum);
            let value_2 = self.Page_getAnnots(value, annotsObj);
            if self.Object_isArray(value_2) != 0 {
                i = 0;
                while i < self.Object_arrayGetLength(annotsObj) {
                    let value_3 = self.Object_arrayGetNF(annotsObj, i, annotObj);
                    if self.Object_isRef(value_3) != 0 {
                        let value_4 = self.Object_getRefNum(annotObj);
                        let value_5 = self.Object_getRefGen(annotObj);
                        let value_6 = self.AcroFormAnnotPage_new(value_4, value_5, pageNum).cast::<Void>();
                        self.GList_append(self.external.c.memory.get(this.annotPages()), value_6);
                    }
                    self.Object_free(annotObj);
                    i += 1;
                }
            }
            self.Object_free(annotsObj);
            pageNum += 1;
        }
        self.external.c.memory.leave(frame);
    }

    fn AcroForm_scanField(&mut self, this: Ptr<AcroForm>, fieldRef: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let fieldObj = self.external.c.memory.local::<Object>(1);
        let kidsObj = self.external.c.memory.local::<Object>(1);
        let kidRef = self.external.c.memory.local::<Object>(1);
        let kidObj = self.external.c.memory.local::<Object>(1);
        let subtypeObj = self.external.c.memory.local::<Object>(1);
        let mut field: Ptr<AcroFormField> = Ptr::null();
        self.Object_init(fieldObj);
        self.Object_init(kidsObj);
        self.Object_init(kidRef);
        self.Object_init(kidObj);
        self.Object_init(subtypeObj);
        let mut isTerminal: i32 = 0;
        let mut i: i32 = 0;
        let value = self.PDFDoc_getXRef(self.external.c.memory.get(this.doc()));
        self.Object_fetch(fieldRef, value, fieldObj, 0);
        if self.Object_isDict(fieldObj) == 0 {
            self.c_error(1, -1, c!(b"AcroForm field object is wrong type"), &[]);
            self.Object_free(fieldObj);
            self.external.c.memory.leave(frame);
            return;
        }
        isTerminal = 1;
        let value_2 = self.Object_dictLookup(fieldObj, c!(b"Kids"), kidsObj, 0);
        if self.Object_isArray(value_2) != 0 {
            isTerminal = 0;
            i = 0;
            while isTerminal == 0 && i < self.Object_arrayGetLength(kidsObj) {
                self.Object_arrayGet(kidsObj, i, kidObj, 0);
                if self.Object_isDict(kidObj) != 0 {
                    let value_3 = self.Object_dictLookup(kidObj, c!(b"Parent"), subtypeObj, 0);
                    if self.Object_isNull(value_3) != 0 {
                        isTerminal = 1;
                    }
                    self.Object_free(subtypeObj);
                }
                self.Object_free(kidObj);
                i += 1;
            }
            if isTerminal == 0 {
                i = 0;
                while isTerminal == 0 && i < self.Object_arrayGetLength(kidsObj) {
                    self.Object_arrayGetNF(kidsObj, i, kidRef);
                    self.AcroForm_scanField(this, kidRef);
                    self.Object_free(kidRef);
                    i += 1;
                }
            }
        }
        self.Object_free(kidsObj);
        if isTerminal != 0 {
            field = self.AcroFormField_load(this, fieldRef);
            if !field.is_null() {
                self.GList_append(self.external.c.memory.get(this.fields()), field.cast::<Void>());
            }
        }
        self.Object_free(fieldObj);
        self.external.c.memory.leave(frame);
    }

    fn AcroForm_init(&mut self, this: Ptr<AcroForm>, docA: Ptr<PDFDoc>, acroFormObjA: Ptr<Object>) {
        self.Object_init(this.acroFormObj());
        self.external.c.memory.set(this.doc(), docA);
        self.Object_copy(acroFormObjA, this.acroFormObj());
        self.external.c.memory.set(this.needAppearances(), 0);
        let value = self.GList_new();
        self.external.c.memory.set(this.annotPages(), value);
        let value_2 = self.GList_new();
        self.external.c.memory.set(this.fields(), value_2);
        self.external.c.memory.set(this.xfaScanner(), Ptr::null());
        self.external.c.memory.set(this.isStaticXFA(), 0);
    }

    fn AcroFormAnnotPage_new(&mut self, annotNumA: i32, annotGenA: i32, pageNumA: i32) -> Ptr<AcroFormAnnotPage> {
        let made: Ptr<AcroFormAnnotPage> = self.external.c.memory.malloc(12).cast::<AcroFormAnnotPage>();
        self.AcroFormAnnotPage_init(made, annotNumA, annotGenA, pageNumA);
        made
    }

    fn AcroFormField_load(&mut self, acroFormA: Ptr<AcroForm>, fieldRefA: Ptr<Object>) -> Ptr<AcroFormField> {
        let frame = self.external.c.memory.enter();
        let fieldObjA = self.external.c.memory.local::<Object>(1);
        let parentObj = self.external.c.memory.local::<Object>(1);
        let parentObj2 = self.external.c.memory.local::<Object>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let mut typeStr: Ptr<GString> = Ptr::null();
        let mut nameA: Ptr<TextString> = Ptr::null();
        let mut xfaName: Ptr<GString> = Ptr::null();
        let mut flagsA: u32 = 0;
        let mut haveFlags: i32 = 0;
        let mut typeFromParentA: i32 = 0;
        let mut typeA: u32 = 0;
        let mut xfaFieldA: Ptr<XFAField> = Ptr::null();
        let mut field: Ptr<AcroFormField> = Ptr::null();
        let mut depth: i32 = 0;
        let mut i0: i32 = 0;
        let mut i1: i32 = 0;
        self.Object_init(fieldObjA);
        self.Object_init(parentObj);
        self.Object_init(parentObj2);
        self.Object_init(obj1);
        self.Object_init(obj2);
        let value = self.PDFDoc_getXRef(self.external.c.memory.get(acroFormA.doc()));
        self.Object_fetch(fieldRefA, value, fieldObjA, 0);
        let value_2 = self.Object_dictLookup(fieldObjA, c!(b"T"), obj1, 0);
        if self.Object_isString(value_2) != 0 {
            let value_3 = self.Object_getString(obj1);
            nameA = self.TextString_new_2(value_3);
        } else {
            nameA = self.TextString_new();
        }
        self.Object_free(obj1);
        let value_4 = self.Object_dictLookup(fieldObjA, c!(b"FT"), obj1, 0);
        if self.Object_isName(value_4) != 0 {
            let value_5 = self.Object_getName(obj1);
            typeStr = self.GString_new_2(value_5);
            typeFromParentA = 0;
        } else {
            typeStr = Ptr::null();
            typeFromParentA = 1;
        }
        self.Object_free(obj1);
        let value_6 = self.Object_dictLookup(fieldObjA, c!(b"Ff"), obj1, 0);
        if self.Object_isInt(value_6) != 0 {
            flagsA = self.Object_getInt(obj1) as u32;
            haveFlags = 1;
        } else {
            flagsA = 0;
            haveFlags = 0;
        }
        self.Object_free(obj1);
        self.Object_dictLookup(fieldObjA, c!(b"Parent"), parentObj, 0);
        depth = 0;
        while self.Object_isDict(parentObj) != 0 && depth < 50 {
            let value_7 = self.Object_dictLookup(parentObj, c!(b"T"), obj1, 0);
            if self.Object_isString(value_7) != 0 {
                if self.TextString_getLength(nameA) != 0 {
                    self.TextString_insert(nameA, 0, b'.' as u32);
                }
                let value_8 = self.Object_getString(obj1);
                self.TextString_insert_3(nameA, 0, value_8);
            }
            self.Object_free(obj1);
            if typeStr.is_null() {
                let value_9 = self.Object_dictLookup(parentObj, c!(b"FT"), obj1, 0);
                if self.Object_isName(value_9) != 0 {
                    let value_10 = self.Object_getName(obj1);
                    typeStr = self.GString_new_2(value_10);
                }
                self.Object_free(obj1);
            }
            if haveFlags == 0 {
                let value_11 = self.Object_dictLookup(parentObj, c!(b"Ff"), obj1, 0);
                if self.Object_isInt(value_11) != 0 {
                    flagsA = self.Object_getInt(obj1) as u32;
                    haveFlags = 1;
                }
                self.Object_free(obj1);
            }
            self.Object_dictLookup(parentObj, c!(b"Parent"), parentObj2, 0);
            self.Object_free(parentObj);
            self.external.c.memory.copy(parentObj, parentObj2);
            depth += 1;
        }
        self.Object_free(parentObj);
        'err1: {
            if typeStr.is_null() {
                self.c_error(1, -1, c!(b"Missing type in AcroForm field"), &[]);
                break 'err1;
            }
            xfaFieldA = Ptr::null();
            if !self.external.c.memory.get(acroFormA.xfaScanner()).is_null() {
                xfaName = self.TextString_toUTF8(nameA);
                i0 = 0;
                while i0 < self.GString_getLength(xfaName) {
                    i1 = i0;
                    while i1 < self.GString_getLength(xfaName) {
                        if self.GString_getChar(xfaName, i1) as i32 == b'.' as i32 {
                            i1 += 1;
                            break;
                        }
                        i1 += 1;
                    }
                    if self.GString_getChar(xfaName, i0) as i32 == b'#' as i32 {
                        self.GString_del(xfaName, i0, i1 - i0);
                    } else {
                        i0 = i1;
                    }
                }
                xfaFieldA = self.XFAScanner_findField(self.external.c.memory.get(acroFormA.xfaScanner()), xfaName);
                self.GString_delete(xfaName);
            }
            if typeFromParentA != 0 && self.GString_cmp_2(typeStr, c!(b"Btn")) == 0 && haveFlags == 0 {
                flagsA = 32768;
            }
            if self.GString_cmp_2(typeStr, c!(b"Btn")) == 0 {
                if flagsA & 65536 != 0 {
                    typeA = 0;
                } else if flagsA & 32768 != 0 {
                    typeA = 1;
                } else {
                    typeA = 2;
                }
            } else if self.GString_cmp_2(typeStr, c!(b"Tx")) == 0 {
                if !xfaFieldA.is_null() && !self.XFAField_getBarcodeInfo(xfaFieldA).is_null() {
                    typeA = 6;
                } else if flagsA & 1048576 != 0 {
                    typeA = 3;
                } else if flagsA & 4096 != 0 {
                    typeA = 4;
                } else {
                    typeA = 5;
                }
            } else if self.GString_cmp_2(typeStr, c!(b"Ch")) == 0 {
                if flagsA & 131072 != 0 {
                    typeA = 7;
                } else {
                    typeA = 8;
                }
            } else if self.GString_cmp_2(typeStr, c!(b"Sig")) == 0 {
                typeA = 9;
            } else {
                self.c_error(1, -1, c!(b"Invalid type in AcroForm field"), &[]);
                break 'err1;
            }
            self.GString_delete(typeStr);
            field = self.AcroFormField_new(acroFormA, fieldRefA, fieldObjA, typeA, nameA, flagsA, typeFromParentA, xfaFieldA);
            self.Object_free(fieldObjA);
            let result = field;
            self.external.c.memory.leave(frame);
            return result;
        }
        self.GString_delete(typeStr);
        self.TextString_delete(nameA);
        self.Object_free(fieldObjA);
        let result_2 = Ptr::null();
        self.external.c.memory.leave(frame);
        result_2
    }

    pub(crate) fn XFAField_delete(&mut self, object: Ptr<XFAField>) {
        if !object.is_null() {
            self.XFAField_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn AcroFormAnnotPage_init(&mut self, this: Ptr<AcroFormAnnotPage>, annotNumA: i32, annotGenA: i32, pageNumA: i32) {
        self.external.c.memory.set(this.annotNum(), annotNumA);
        self.external.c.memory.set(this.annotGen(), annotGenA);
        self.external.c.memory.set(this.pageNum(), pageNumA);
    }

    fn TextString_getLength(&mut self, this: Ptr<TextString>) -> i32 {
        self.external.c.memory.get(this.len())
    }

    fn XFAField_getBarcodeInfo(&mut self, this: Ptr<XFAField>) -> Ptr<XFAFieldBarcodeInfo> {
        self.external.c.memory.get(this.barcodeInfo())
    }

    fn AcroFormField_new(&mut self, acroFormA: Ptr<AcroForm>, fieldRefA: Ptr<Object>, fieldObjA: Ptr<Object>, typeA: u32, nameA: Ptr<TextString>, flagsA: u32, typeFromParentA: i32, xfaFieldA: Ptr<XFAField>) -> Ptr<AcroFormField> {
        let made: Ptr<AcroFormField> = self.external.c.memory.malloc(72).cast::<AcroFormField>();
        self.AcroFormField_init(made, acroFormA, fieldRefA, fieldObjA, typeA, nameA, flagsA, typeFromParentA, xfaFieldA);
        made
    }

    fn AcroFormField_init(&mut self, this: Ptr<AcroFormField>, acroFormA: Ptr<AcroForm>, fieldRefA: Ptr<Object>, fieldObjA: Ptr<Object>, typeA: u32, nameA: Ptr<TextString>, flagsA: u32, typeFromParentA: i32, xfaFieldA: Ptr<XFAField>) {
        self.Object_init(this.fieldRef());
        self.Object_init(this.fieldObj());
        self.external.c.memory.set(this.acroForm(), acroFormA);
        self.Object_copy(fieldRefA, this.fieldRef());
        self.Object_copy(fieldObjA, this.fieldObj());
        self.external.c.memory.set(this.type_(), typeA);
        self.external.c.memory.set(this.name(), nameA);
        self.external.c.memory.set(this.flags(), flagsA);
        self.external.c.memory.set(this.typeFromParent(), typeFromParentA);
        self.external.c.memory.set(this.xfaField(), xfaFieldA);
    }

    pub(crate) fn XFAFieldPictureInfo_delete(&mut self, object: Ptr<XFAFieldPictureInfo>) {
        if !object.is_null() {
            self.XFAFieldPictureInfo_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn XFAFieldBarcodeInfo_delete(&mut self, object: Ptr<XFAFieldBarcodeInfo>) {
        if !object.is_null() {
            self.XFAFieldBarcodeInfo_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn XFAScanner_drop_virtual(&mut self, this: Ptr<XFAScanner>) {
        match self.external.c.memory.get(this.class()) {
            73 => {
                self.XFAScanner_drop(this);
            }
            _ => {}
        }
    }
}
