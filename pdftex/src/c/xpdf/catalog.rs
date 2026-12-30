//! From `Catalog`.

use crate::Tex;
use crate::system::search::tree;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Catalog_findPage(&mut self, this: Ptr<Catalog>, num: i32, gen_: i32) -> i32 {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.numPages()) {
            if self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(i)).is_null() {
                self.Catalog_loadPage(this, i + 1);
            }
            if self.external.c.memory.get(self.external.c.memory.get(this.pageRefs()).at(i).num()) == num && self.external.c.memory.get(self.external.c.memory.get(this.pageRefs()).at(i).gen_()) == gen_ {
                return i + 1;
            }
            i += 1;
        }
        0
    }

    pub(crate) fn Catalog_getPage(&mut self, this: Ptr<Catalog>, i: i32) -> Ptr<Page> {
        let mut page: Ptr<Page> = Ptr::null();
        if self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(i - 1)).is_null() {
            self.Catalog_loadPage(this, i);
        }
        page = self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(i - 1));
        page
    }

    pub(crate) fn Catalog_getPageRef(&mut self, this: Ptr<Catalog>, i: i32) -> Ptr<Ref> {
        let mut pageRef: Ptr<Ref> = Ptr::null();
        if self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(i - 1)).is_null() {
            self.Catalog_loadPage(this, i);
        }
        pageRef = self.external.c.memory.get(this.pageRefs()).at(i - 1);
        pageRef
    }

    pub(crate) fn Catalog_findDest(&mut self, this: Ptr<Catalog>, name: Ptr<GString>) -> Ptr<LinkDest> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let mut dest: Ptr<LinkDest> = Ptr::null();
        self.Object_init(obj1);
        self.Object_init(obj2);
        let mut found: i32 = 0;
        found = 0;
        if self.Object_isDict(this.dests()) != 0 {
            let value = self.GString_getCString(name);
            let value_2 = self.Object_dictLookup(this.dests(), value, obj1, 0);
            if self.Object_isNull(value_2) == 0 {
                found = 1;
            } else {
                self.Object_free(obj1);
            }
        }
        if found == 0 && self.Object_isDict(this.nameTree()) != 0 {
            let value_3 = self.Catalog_findDestInTree(this, this.nameTree(), name, obj1);
            if self.Object_isNull(value_3) == 0 {
                found = 1;
            } else {
                self.Object_free(obj1);
            }
        }
        if found == 0 {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        dest = Ptr::null();
        if self.Object_isArray(obj1) != 0 {
            let value_4 = self.Object_getArray(obj1);
            dest = self.LinkDest_new(value_4);
        } else if self.Object_isDict(obj1) != 0 {
            let value_5 = self.Object_dictLookup(obj1, c!(b"D"), obj2, 0);
            if self.Object_isArray(value_5) != 0 {
                let value_6 = self.Object_getArray(obj2);
                dest = self.LinkDest_new(value_6);
            } else {
                self.c_error(0, -1, c!(b"Bad named destination value"), &[]);
            }
            self.Object_free(obj2);
        } else {
            self.c_error(0, -1, c!(b"Bad named destination value"), &[]);
        }
        self.Object_free(obj1);
        if !dest.is_null() && self.LinkDest_isOk(dest) == 0 {
            self.external.c.memory.free(dest.cast::<Void>());
            dest = Ptr::null();
        }
        let result_2 = dest;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn Catalog_loadPage(&mut self, this: Ptr<Catalog>, pg: i32) {
        self.Catalog_loadPage2(this, pg, pg - 1, self.external.c.memory.get(this.pageTree()));
    }

    fn Catalog_findDestInTree(&mut self, this: Ptr<Catalog>, tree: Ptr<Object>, name: Ptr<GString>, obj: Ptr<Object>) -> Ptr<Object> {
        let frame = self.external.c.memory.enter();
        let names = self.external.c.memory.local::<Object>(1);
        let name1 = self.external.c.memory.local::<Object>(1);
        let kids = self.external.c.memory.local::<Object>(1);
        let kid = self.external.c.memory.local::<Object>(1);
        let limits = self.external.c.memory.local::<Object>(1);
        let low = self.external.c.memory.local::<Object>(1);
        let high = self.external.c.memory.local::<Object>(1);
        self.Object_init(names);
        self.Object_init(name1);
        self.Object_init(kids);
        self.Object_init(kid);
        self.Object_init(limits);
        self.Object_init(low);
        self.Object_init(high);
        let mut done: i32 = 0;
        let mut found: i32 = 0;
        let mut cmp_: i32 = 0;
        let mut i: i32 = 0;
        let value = self.Object_dictLookup(tree, c!(b"Names"), names, 0);
        if self.Object_isArray(value) != 0 {
            found = 0;
            done = found;
            i = 0;
            while done == 0 && i < self.Object_arrayGetLength(names) {
                let value_2 = self.Object_arrayGet(names, i, name1, 0);
                if self.Object_isString(value_2) != 0 {
                    let value_3 = self.Object_getString(name1);
                    cmp_ = self.GString_cmp(name, value_3);
                    if cmp_ == 0 {
                        self.Object_arrayGet(names, i + 1, obj, 0);
                        found = 1;
                        done = 1;
                    } else if cmp_ < 0 {
                        done = 1;
                    }
                }
                self.Object_free(name1);
                i += 2;
            }
            self.Object_free(names);
            if found == 0 {
                self.Object_initNull(obj);
            }
            let result = obj;
            self.external.c.memory.leave(frame);
            return result;
        }
        self.Object_free(names);
        done = 0;
        let value_4 = self.Object_dictLookup(tree, c!(b"Kids"), kids, 0);
        if self.Object_isArray(value_4) != 0 {
            i = 0;
            while done == 0 && i < self.Object_arrayGetLength(kids) {
                let value_5 = self.Object_arrayGet(kids, i, kid, 0);
                if self.Object_isDict(value_5) != 0 {
                    let value_6 = self.Object_dictLookup(kid, c!(b"Limits"), limits, 0);
                    if self.Object_isArray(value_6) != 0 {
                        let value_7 = self.Object_arrayGet(limits, 0, low, 0);
                        if self.Object_isString(value_7) != 0 && {
                            let value_8 = self.Object_getString(low);
                            self.GString_cmp(name, value_8) >= 0
                        } {
                            let value_9 = self.Object_arrayGet(limits, 1, high, 0);
                            if self.Object_isString(value_9) != 0 && {
                                let value_10 = self.Object_getString(high);
                                self.GString_cmp(name, value_10) <= 0
                            } {
                                self.Catalog_findDestInTree(this, kid, name, obj);
                                done = 1;
                            }
                            self.Object_free(high);
                        }
                        self.Object_free(low);
                    }
                    self.Object_free(limits);
                }
                self.Object_free(kid);
                i += 1;
            }
        }
        self.Object_free(kids);
        if done == 0 {
            self.Object_initNull(obj);
        }
        let result_2 = obj;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn Catalog_loadPage2(&mut self, this: Ptr<Catalog>, pg: i32, mut relPg: i32, node: Ptr<PageTreeNode>) {
        let frame = self.external.c.memory.enter();
        let temporary = self.external.c.memory.local::<Ref>(1);
        let pageRefObj = self.external.c.memory.local::<Object>(1);
        let pageObj = self.external.c.memory.local::<Object>(1);
        let kidsObj = self.external.c.memory.local::<Object>(1);
        let kidRefObj = self.external.c.memory.local::<Object>(1);
        let kidObj = self.external.c.memory.local::<Object>(1);
        let countObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(pageRefObj);
        self.Object_init(pageObj);
        self.Object_init(kidsObj);
        self.Object_init(kidRefObj);
        self.Object_init(kidObj);
        self.Object_init(countObj);
        let mut kidNode: Ptr<PageTreeNode> = Ptr::null();
        let mut p: Ptr<PageTreeNode> = Ptr::null();
        let mut attrs: Ptr<PageAttrs> = Ptr::null();
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        if relPg >= self.external.c.memory.get(node.count()) {
            self.c_error(1, -1, c!(b"Internal error in page tree"), &[]);
            let value = self.Page_new_2(self.external.c.memory.get(this.doc()), pg);
            self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(pg - 1), value);
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(node.kids()).is_null() {
            p = self.external.c.memory.get(node.parent());
            while !p.is_null() {
                if self.external.c.memory.get(node.ref_().num()) == self.external.c.memory.get(p.ref_().num()) && self.external.c.memory.get(node.ref_().gen_()) == self.external.c.memory.get(p.ref_().gen_()) {
                    self.c_error(1, -1, c!(b"Loop in Pages tree"), &[]);
                    let value_2 = self.Page_new_2(self.external.c.memory.get(this.doc()), pg);
                    self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(pg - 1), value_2);
                    self.external.c.memory.leave(frame);
                    return;
                }
                p = self.external.c.memory.get(p.parent());
            }
            self.Object_initRef(pageRefObj, self.external.c.memory.get(node.ref_().num()), self.external.c.memory.get(node.ref_().gen_()));
            let value_3 = self.Object_fetch(pageRefObj, self.external.c.memory.get(this.xref()), pageObj, 0);
            if self.Object_isDict(value_3) == 0 {
                let value_4 = self.Object_getTypeName(pageObj);
                self.c_error(1, -1, c!(b"Page tree object is wrong type ({0:s})"), &[value_4.into()]);
                self.Object_free(pageObj);
                self.Object_free(pageRefObj);
                let value_5 = self.Page_new_2(self.external.c.memory.get(this.doc()), pg);
                self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(pg - 1), value_5);
                self.external.c.memory.leave(frame);
                return;
            }
            let value_6 = self.Object_getDict(pageObj);
            attrs = self.PageAttrs_new(if !self.external.c.memory.get(node.parent()).is_null() { self.external.c.memory.get(self.external.c.memory.get(node.parent()).attrs()) } else { Ptr::null() }, value_6, self.external.c.memory.get(this.xref()));
            let value_7 = self.Object_dictLookup(pageObj, c!(b"Kids"), kidsObj, 0);
            if self.Object_isArray(value_7) != 0 {
                self.external.c.memory.set(node.attrs(), attrs);
                let value_8 = self.GList_new();
                self.external.c.memory.set(node.kids(), value_8);
                i = 0;
                while i < self.Object_arrayGetLength(kidsObj) {
                    let value_9 = self.Object_arrayGetNF(kidsObj, i, kidRefObj);
                    if self.Object_isRef(value_9) != 0 {
                        let value_10 = self.Object_fetch(kidRefObj, self.external.c.memory.get(this.xref()), kidObj, 0);
                        if self.Object_isDict(value_10) != 0 {
                            let value_11 = self.Object_dictLookup(kidObj, c!(b"Count"), countObj, 0);
                            if self.Object_isInt(value_11) != 0 {
                                count = self.Object_getInt(countObj);
                            } else {
                                count = 1;
                            }
                            self.Object_free(countObj);
                            self.Object_getRef(kidRefObj, temporary);
                            let value_12 = self.PageTreeNode_new(temporary, count, node).cast::<Void>();
                            self.GList_append(self.external.c.memory.get(node.kids()), value_12);
                        } else {
                            let value_13 = self.Object_getTypeName(kidObj);
                            self.c_error(1, -1, c!(b"Page tree object is wrong type ({0:s})"), &[value_13.into()]);
                        }
                        self.Object_free(kidObj);
                    } else {
                        let value_14 = self.Object_getTypeName(kidRefObj);
                        self.c_error(1, -1, c!(b"Page tree reference is wrong type ({0:s})"), &[value_14.into()]);
                    }
                    self.Object_free(kidRefObj);
                    i += 1;
                }
            } else {
                self.external.c.memory.copy(self.external.c.memory.get(this.pageRefs()).at(pg - 1), node.ref_());
                let value_15 = self.Object_getDict(pageObj);
                let value_16 = self.Page_new(self.external.c.memory.get(this.doc()), pg, value_15, attrs);
                self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(pg - 1), value_16);
                if self.Page_isOk(self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(pg - 1))) == 0 {
                    self.Page_delete(self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(pg - 1)));
                    let value_17 = self.Page_new_2(self.external.c.memory.get(this.doc()), pg);
                    self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(pg - 1), value_17);
                }
            }
            self.Object_free(kidsObj);
            self.Object_free(pageObj);
            self.Object_free(pageRefObj);
        }
        if !self.external.c.memory.get(node.kids()).is_null() {
            i = 0;
            'repeat: while i < self.GList_getLength(self.external.c.memory.get(node.kids())) {
                kidNode = self.GList_get(self.external.c.memory.get(node.kids()), i).cast::<PageTreeNode>();
                if relPg < self.external.c.memory.get(kidNode.count()) {
                    self.Catalog_loadPage2(this, pg, relPg, kidNode);
                    break 'repeat;
                }
                relPg -= self.external.c.memory.get(kidNode.count());
                i += 1;
            }
            if i == self.GList_getLength(self.external.c.memory.get(node.kids())) {
                self.c_error(1, -1, c!(b"Invalid page count in page tree"), &[]);
                let value_18 = self.Page_new_2(self.external.c.memory.get(this.doc()), pg);
                self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(pg - 1), value_18);
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn PageTreeNode_new(&mut self, refA: Ptr<Ref>, countA: i32, parentA: Ptr<PageTreeNode>) -> Ptr<PageTreeNode> {
        let made: Ptr<PageTreeNode> = self.external.c.memory.malloc(40).cast::<PageTreeNode>();
        self.PageTreeNode_init(made, refA, countA, parentA);
        made
    }

    pub(crate) fn Catalog_drop(&mut self, this: Ptr<Catalog>) {
        let mut i: i32 = 0;
        if !self.external.c.memory.get(this.pageTree()).is_null() {
            self.PageTreeNode_delete(self.external.c.memory.get(this.pageTree()));
        }
        if !self.external.c.memory.get(this.pages()).is_null() {
            i = 0;
            while i < self.external.c.memory.get(this.numPages()) {
                if !self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(i)).is_null() {
                    self.Page_delete(self.external.c.memory.get(self.external.c.memory.get(this.pages()).at(i)));
                }
                i += 1;
            }
            self.gfree(self.external.c.memory.get(this.pages()).cast::<Void>());
            self.gfree(self.external.c.memory.get(this.pageRefs()).cast::<Void>());
        }
        self.Object_free(this.dests());
        self.Object_free(this.nameTree());
        if !self.external.c.memory.get(this.baseURI()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.baseURI()));
        }
        self.Object_free(this.metadata());
        self.Object_free(this.structTreeRoot());
        self.Object_free(this.outline());
        self.Object_free(this.acroForm());
        if !self.external.c.memory.get(this.form()).is_null() {
            self.AcroForm_delete(self.external.c.memory.get(this.form()));
        }
        self.Object_free(this.ocProperties());
        if !self.external.c.memory.get(this.embeddedFiles()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.embeddedFiles());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value = self.GList_get(_list, _i).cast::<EmbeddedFile>();
                        self.EmbeddedFile_delete(value);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
        }
        if !self.external.c.memory.get(this.pageLabels()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.pageLabels());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value_2 = self.GList_get(_list, _i).cast::<PageLabelNode>();
                        self.PageLabelNode_delete(value_2);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
        }
        self.Object_free(this.viewerPrefs());
    }

    fn PageTreeNode_init(&mut self, this: Ptr<PageTreeNode>, refA_from: Ptr<Ref>, countA: i32, parentA: Ptr<PageTreeNode>) {
        let frame = self.external.c.memory.enter();
        let refA = self.external.c.memory.local::<Ref>(1);
        self.external.c.memory.copy(refA, refA_from);
        self.external.c.memory.copy(this.ref_(), refA);
        self.external.c.memory.set(this.count(), countA);
        self.external.c.memory.set(this.parent(), parentA);
        self.external.c.memory.set(this.kids(), Ptr::null());
        self.external.c.memory.set(this.attrs(), Ptr::null());
        self.external.c.memory.leave(frame);
    }

    fn PageTreeNode_delete(&mut self, object: Ptr<PageTreeNode>) {
        if !object.is_null() {
            self.PageTreeNode_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn EmbeddedFile_delete(&mut self, object: Ptr<EmbeddedFile>) {
        if !object.is_null() {
            self.EmbeddedFile_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn PageLabelNode_delete(&mut self, object: Ptr<PageLabelNode>) {
        if !object.is_null() {
            self.PageLabelNode_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn Catalog_new(&mut self, docA: Ptr<PDFDoc>) -> Ptr<Catalog> {
        let made: Ptr<Catalog> = self.external.c.memory.malloc(224).cast::<Catalog>();
        self.Catalog_init(made, docA);
        made
    }

    fn PageTreeNode_drop(&mut self, this: Ptr<PageTreeNode>) {
        self.PageAttrs_delete(self.external.c.memory.get(this.attrs()));
        if !self.external.c.memory.get(this.kids()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.kids());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value = self.GList_get(_list, _i).cast::<PageTreeNode>();
                        self.PageTreeNode_delete(value);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
        }
    }

    fn EmbeddedFile_drop(&mut self, this: Ptr<EmbeddedFile>) {
        self.TextString_delete(self.external.c.memory.get(this.name()));
        self.Object_free(this.streamRef());
    }

    fn PageLabelNode_drop(&mut self, this: Ptr<PageLabelNode>) {
        self.TextString_delete(self.external.c.memory.get(this.prefix()));
    }

    fn Catalog_init(&mut self, this: Ptr<Catalog>, docA: Ptr<PDFDoc>) {
        let frame = self.external.c.memory.enter();
        let catDict = self.external.c.memory.local::<Object>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.Object_init(this.dests());
        self.Object_init(this.nameTree());
        self.Object_init(this.metadata());
        self.Object_init(this.structTreeRoot());
        self.Object_init(this.outline());
        self.Object_init(this.acroForm());
        self.Object_init(this.ocProperties());
        self.Object_init(this.viewerPrefs());
        self.Object_init(catDict);
        self.Object_init(obj);
        self.Object_init(obj2);
        self.external.c.memory.set(this.ok(), 1);
        self.external.c.memory.set(this.doc(), docA);
        let value = self.PDFDoc_getXRef(self.external.c.memory.get(this.doc()));
        self.external.c.memory.set(this.xref(), value);
        self.external.c.memory.set(this.pageTree(), Ptr::null());
        self.external.c.memory.set(this.pages(), Ptr::null());
        self.external.c.memory.set(this.pageRefs(), Ptr::null());
        self.external.c.memory.set(this.numPages(), 0);
        self.external.c.memory.set(this.baseURI(), Ptr::null());
        self.external.c.memory.set(this.form(), Ptr::null());
        self.external.c.memory.set(this.embeddedFiles(), Ptr::null());
        self.external.c.memory.set(this.pageLabels(), Ptr::null());
        self.XRef_getCatalog(self.external.c.memory.get(this.xref()), catDict);
        'err1: {
            if self.Object_isDict(catDict) == 0 {
                let value_2 = self.Object_getTypeName(catDict);
                self.c_error(1, -1, c!(b"Catalog object is wrong type ({0:s})"), &[value_2.into()]);
                break 'err1;
            }
            if self.Catalog_readPageTree(this, catDict) == 0 {
                break 'err1;
            }
            self.Object_dictLookup(catDict, c!(b"Dests"), this.dests(), 0);
            let value_3 = self.Object_dictLookup(catDict, c!(b"Names"), obj, 0);
            if self.Object_isDict(value_3) != 0 {
                self.Object_dictLookup(obj, c!(b"Dests"), this.nameTree(), 0);
            } else {
                self.Object_initNull(this.nameTree());
            }
            self.Object_free(obj);
            let value_4 = self.Object_dictLookup(catDict, c!(b"URI"), obj, 0);
            if self.Object_isDict(value_4) != 0 {
                let value_5 = self.Object_dictLookup(obj, c!(b"Base"), obj2, 0);
                if self.Object_isString(value_5) != 0 {
                    let value_6 = self.Object_getString(obj2);
                    let value_7 = self.GString_copy(value_6);
                    self.external.c.memory.set(this.baseURI(), value_7);
                }
                self.Object_free(obj2);
            }
            self.Object_free(obj);
            if self.external.c.memory.get(this.baseURI()).is_null() || self.GString_getLength(self.external.c.memory.get(this.baseURI())) == 0 {
                if !self.external.c.memory.get(this.baseURI()).is_null() {
                    self.GString_delete(self.external.c.memory.get(this.baseURI()));
                }
                if !self.PDFDoc_getFileName(self.external.c.memory.get(this.doc())).is_null() {
                    let value_8 = self.PDFDoc_getFileName(self.external.c.memory.get(this.doc()));
                    let value_9 = self.GString_getCString(value_8);
                    let value_10 = self.grabPath(value_9);
                    let value_11 = self.makePathAbsolute(value_10);
                    self.external.c.memory.set(this.baseURI(), value_11);
                    if self.GString_getChar(self.external.c.memory.get(this.baseURI()), 0) as i32 == b'/' as i32 {
                        self.GString_insert_3(self.external.c.memory.get(this.baseURI()), 0, c!(b"file://localhost"));
                    } else {
                        self.GString_insert_3(self.external.c.memory.get(this.baseURI()), 0, c!(b"file://localhost/"));
                    }
                } else {
                    let value_12 = self.GString_new_2(c!(b"file://localhost/"));
                    self.external.c.memory.set(this.baseURI(), value_12);
                }
            }
            self.Object_dictLookup(catDict, c!(b"Metadata"), this.metadata(), 0);
            self.Object_dictLookup(catDict, c!(b"StructTreeRoot"), this.structTreeRoot(), 0);
            self.Object_dictLookup(catDict, c!(b"Outlines"), this.outline(), 0);
            self.Object_dictLookup(catDict, c!(b"AcroForm"), this.acroForm(), 0);
            let value_13 = self.Object_dictLookup(catDict, c!(b"NeedsRendering"), obj, 0);
            let value_14 = i32::from(self.Object_isBool(value_13) != 0 && self.Object_getBool(obj) != 0);
            self.external.c.memory.set(this.needsRendering(), value_14);
            self.Object_free(obj);
            let value_15 = self.AcroForm_load(self.external.c.memory.get(this.doc()), this, this.acroForm());
            self.external.c.memory.set(this.form(), value_15);
            self.Object_dictLookup(catDict, c!(b"OCProperties"), this.ocProperties(), 0);
            let value_16 = self.Object_getDict(catDict);
            self.Catalog_readEmbeddedFileList(this, value_16);
            self.Object_dictLookupNF(catDict, c!(b"ViewerPreferences"), this.viewerPrefs());
            let value_17 = self.Object_dictLookup(catDict, c!(b"PageLabels"), obj, 0);
            if self.Object_isDict(value_17) != 0 {
                self.Catalog_readPageLabelTree(this, obj);
            }
            self.Object_free(obj);
            self.Object_free(catDict);
            self.external.c.memory.leave(frame);
            return;
        }
        self.Object_free(catDict);
        self.Object_initNull(this.dests());
        self.Object_initNull(this.nameTree());
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.leave(frame);
    }

    fn Catalog_readPageTree(&mut self, this: Ptr<Catalog>, catDict: Ptr<Object>) -> i32 {
        let frame = self.external.c.memory.enter();
        let temporary = self.external.c.memory.local::<Ref>(1);
        let topPagesRef = self.external.c.memory.local::<Object>(1);
        let topPagesObj = self.external.c.memory.local::<Object>(1);
        let countObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(topPagesRef);
        self.Object_init(topPagesObj);
        self.Object_init(countObj);
        let mut i: i32 = 0;
        let value = self.Object_dictLookupNF(catDict, c!(b"Pages"), topPagesRef);
        if self.Object_isRef(value) == 0 {
            let value_2 = self.Object_getTypeName(topPagesRef);
            self.c_error(1, -1, c!(b"Top-level pages reference is wrong type ({0:s})"), &[value_2.into()]);
            self.Object_free(topPagesRef);
            self.external.c.memory.leave(frame);
            return 0;
        }
        let value_3 = self.Object_fetch(topPagesRef, self.external.c.memory.get(this.xref()), topPagesObj, 0);
        if self.Object_isDict(value_3) == 0 {
            let value_4 = self.Object_getTypeName(topPagesObj);
            self.c_error(1, -1, c!(b"Top-level pages object is wrong type ({0:s})"), &[value_4.into()]);
            self.Object_free(topPagesObj);
            self.Object_free(topPagesRef);
            self.external.c.memory.leave(frame);
            return 0;
        }
        let value_5 = self.Object_dictLookup(topPagesObj, c!(b"Count"), countObj, 0);
        if self.Object_isInt(value_5) != 0 {
            let value_6 = self.Object_getInt(countObj);
            self.external.c.memory.set(this.numPages(), value_6);
            if self.external.c.memory.get(this.numPages()) == 0 || self.external.c.memory.get(this.numPages()) > 50000 {
                let value_7 = self.Catalog_countPageTree(this, topPagesObj);
                self.external.c.memory.set(this.numPages(), value_7);
            }
        } else {
            self.external.c.memory.set(this.numPages(), 1);
        }
        self.Object_free(countObj);
        if self.external.c.memory.get(this.numPages()) < 0 {
            self.c_error(1, -1, c!(b"Invalid page count"), &[]);
            self.Object_free(topPagesObj);
            self.Object_free(topPagesRef);
            self.external.c.memory.set(this.numPages(), 0);
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.Object_getRef(topPagesRef, temporary);
        let value_8 = self.PageTreeNode_new(temporary, self.external.c.memory.get(this.numPages()), Ptr::null());
        self.external.c.memory.set(this.pageTree(), value_8);
        self.Object_free(topPagesObj);
        self.Object_free(topPagesRef);
        let value_9 = self.greallocn(self.external.c.memory.get(this.pages()).cast::<Void>(), self.external.c.memory.get(this.numPages()), 8).cast::<Ptr<Page>>();
        self.external.c.memory.set(this.pages(), value_9);
        let value_10 = self.greallocn(self.external.c.memory.get(this.pageRefs()).cast::<Void>(), self.external.c.memory.get(this.numPages()), 8).cast::<Ref>();
        self.external.c.memory.set(this.pageRefs(), value_10);
        i = 0;
        while i < self.external.c.memory.get(this.numPages()) {
            self.external.c.memory.set(self.external.c.memory.get(this.pages()).at(i), Ptr::null());
            self.external.c.memory.set(self.external.c.memory.get(this.pageRefs()).at(i).num(), -1);
            self.external.c.memory.set(self.external.c.memory.get(this.pageRefs()).at(i).gen_(), -1);
            i += 1;
        }
        self.external.c.memory.leave(frame);
        1
    }

    fn Catalog_readEmbeddedFileList(&mut self, this: Ptr<Catalog>, catDict: Ptr<Dict>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj1);
        self.Object_init(obj2);
        let mut touchedObjs: Ptr<i8> = Ptr::null();
        let value = self.Dict_lookup(catDict, c!(b"Names"), obj1, 0);
        if self.Object_isDict(value) != 0 {
            let value_2 = self.Object_dictLookup(obj1, c!(b"EmbeddedFiles"), obj2, 0);
            if self.Object_isDict(value_2) != 0 {
                self.Catalog_readEmbeddedFileTree(this, obj2);
            }
            self.Object_free(obj2);
        }
        self.Object_free(obj1);
        let value_3 = self.XRef_getNumObjects(self.external.c.memory.get(this.xref()));
        touchedObjs = self.gmalloc(value_3).cast::<i8>();
        let value_4 = self.XRef_getNumObjects(self.external.c.memory.get(this.xref())) as u64;
        self.external.c.memory.memset(touchedObjs.cast::<Void>(), 0, value_4);
        let value_5 = self.Dict_lookupNF(catDict, c!(b"Pages"), obj1);
        self.Catalog_readFileAttachmentAnnots(this, value_5, touchedObjs);
        self.Object_free(obj1);
        self.gfree(touchedObjs.cast::<Void>());
        self.external.c.memory.leave(frame);
    }

    fn Catalog_readPageLabelTree(&mut self, this: Ptr<Catalog>, root: Ptr<Object>) {
        let mut label0: Ptr<PageLabelNode> = Ptr::null();
        let mut label1: Ptr<PageLabelNode> = Ptr::null();
        let mut i: i32 = 0;
        let value = self.GList_new();
        self.external.c.memory.set(this.pageLabels(), value);
        self.Catalog_readPageLabelTree2(this, root);
        if self.GList_getLength(self.external.c.memory.get(this.pageLabels())) == 0 {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.pageLabels());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value_2 = self.GList_get(_list, _i).cast::<PageLabelNode>();
                        self.PageLabelNode_delete(value_2);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
            self.external.c.memory.set(this.pageLabels(), Ptr::null());
            return;
        }
        label0 = self.GList_get(self.external.c.memory.get(this.pageLabels()), 0).cast::<PageLabelNode>();
        i = 1;
        while i < self.GList_getLength(self.external.c.memory.get(this.pageLabels())) {
            label1 = self.GList_get(self.external.c.memory.get(this.pageLabels()), i).cast::<PageLabelNode>();
            self.external.c.memory.set(label0.lastPage(), self.external.c.memory.get(label1.firstPage()) - 1);
            label0 = label1;
            i += 1;
        }
        self.external.c.memory.set(label0.lastPage(), self.external.c.memory.get(this.numPages()));
    }

    fn Catalog_countPageTree(&mut self, this: Ptr<Catalog>, pagesObj: Ptr<Object>) -> i32 {
        let frame = self.external.c.memory.enter();
        let kids = self.external.c.memory.local::<Object>(1);
        let kid = self.external.c.memory.local::<Object>(1);
        self.Object_init(kids);
        self.Object_init(kid);
        let mut n: i32 = 0;
        let mut n2: i32 = 0;
        let mut i: i32 = 0;
        if self.Object_isDict(pagesObj) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        let value = self.Object_dictLookup(pagesObj, c!(b"Kids"), kids, 0);
        if self.Object_isArray(value) != 0 {
            n = 0;
            i = 0;
            while i < self.Object_arrayGetLength(kids) {
                self.Object_arrayGet(kids, i, kid, 0);
                n2 = self.Catalog_countPageTree(this, kid);
                if n2 < 2147483647 - n {
                    n += n2;
                } else {
                    self.c_error(1, -1, c!(b"Page tree contains too many pages"), &[]);
                    n = 2147483647;
                }
                self.Object_free(kid);
                i += 1;
            }
        } else {
            n = 1;
        }
        self.Object_free(kids);
        let result = n;
        self.external.c.memory.leave(frame);
        result
    }

    fn Catalog_readEmbeddedFileTree(&mut self, this: Ptr<Catalog>, node: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let kidsObj = self.external.c.memory.local::<Object>(1);
        let kidObj = self.external.c.memory.local::<Object>(1);
        let namesObj = self.external.c.memory.local::<Object>(1);
        let nameObj = self.external.c.memory.local::<Object>(1);
        let fileSpecObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(kidsObj);
        self.Object_init(kidObj);
        self.Object_init(namesObj);
        self.Object_init(nameObj);
        self.Object_init(fileSpecObj);
        let mut i: i32 = 0;
        let value = self.Object_dictLookup(node, c!(b"Kids"), kidsObj, 0);
        if self.Object_isArray(value) != 0 {
            i = 0;
            while i < self.Object_arrayGetLength(kidsObj) {
                let value_2 = self.Object_arrayGet(kidsObj, i, kidObj, 0);
                if self.Object_isDict(value_2) != 0 {
                    self.Catalog_readEmbeddedFileTree(this, kidObj);
                }
                self.Object_free(kidObj);
                i += 1;
            }
        } else {
            let value_3 = self.Object_dictLookup(node, c!(b"Names"), namesObj, 0);
            if self.Object_isArray(value_3) != 0 {
                i = 0;
                while i + 1 < self.Object_arrayGetLength(namesObj) {
                    self.Object_arrayGet(namesObj, i, nameObj, 0);
                    self.Object_arrayGet(namesObj, i + 1, fileSpecObj, 0);
                    self.Catalog_readEmbeddedFile(this, fileSpecObj, nameObj);
                    self.Object_free(nameObj);
                    self.Object_free(fileSpecObj);
                    i += 1;
                }
            }
            self.Object_free(namesObj);
        }
        self.Object_free(kidsObj);
        self.external.c.memory.leave(frame);
    }

    fn Catalog_readFileAttachmentAnnots(&mut self, this: Ptr<Catalog>, pageNodeRef: Ptr<Object>, touchedObjs: Ptr<i8>) {
        let frame = self.external.c.memory.enter();
        let pageNode = self.external.c.memory.local::<Object>(1);
        let kids = self.external.c.memory.local::<Object>(1);
        let kid = self.external.c.memory.local::<Object>(1);
        let annots = self.external.c.memory.local::<Object>(1);
        let annot = self.external.c.memory.local::<Object>(1);
        let subtype = self.external.c.memory.local::<Object>(1);
        let fileSpec = self.external.c.memory.local::<Object>(1);
        let contents = self.external.c.memory.local::<Object>(1);
        self.Object_init(pageNode);
        self.Object_init(kids);
        self.Object_init(kid);
        self.Object_init(annots);
        self.Object_init(annot);
        self.Object_init(subtype);
        self.Object_init(fileSpec);
        self.Object_init(contents);
        let mut i: i32 = 0;
        if self.Object_getRefNum(pageNodeRef) < 0 || self.Object_getRefNum(pageNodeRef) >= self.XRef_getNumObjects(self.external.c.memory.get(this.xref())) {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.Object_isRef(pageNodeRef) != 0 {
            let value = self.Object_getRefNum(pageNodeRef);
            if self.external.c.memory.get(touchedObjs.at(value)) != 0 {
                self.external.c.memory.leave(frame);
                return;
            }
            let value_2 = self.Object_getRefNum(pageNodeRef);
            self.external.c.memory.set(touchedObjs.at(value_2), 1);
            let value_3 = self.Object_getRefNum(pageNodeRef);
            let value_4 = self.Object_getRefGen(pageNodeRef);
            self.XRef_fetch(self.external.c.memory.get(this.xref()), value_3, value_4, pageNode, 0);
        } else {
            self.Object_copy(pageNodeRef, pageNode);
        }
        if self.Object_isDict(pageNode) != 0 {
            let value_5 = self.Object_dictLookup(pageNode, c!(b"Kids"), kids, 0);
            if self.Object_isArray(value_5) != 0 {
                i = 0;
                while i < self.Object_arrayGetLength(kids) {
                    let value_6 = self.Object_arrayGetNF(kids, i, kid);
                    self.Catalog_readFileAttachmentAnnots(this, value_6, touchedObjs);
                    self.Object_free(kid);
                    i += 1;
                }
            } else {
                let value_7 = self.Object_dictLookup(pageNode, c!(b"Annots"), annots, 0);
                if self.Object_isArray(value_7) != 0 {
                    i = 0;
                    while i < self.Object_arrayGetLength(annots) {
                        let value_8 = self.Object_arrayGet(annots, i, annot, 0);
                        if self.Object_isDict(value_8) != 0 {
                            let value_9 = self.Object_dictLookup(annot, c!(b"Subtype"), subtype, 0);
                            if self.Object_isName_2(value_9, c!(b"FileAttachment")) != 0 {
                                if !self.Object_dictLookup(annot, c!(b"FS"), fileSpec, 0).is_null() {
                                    let value_10 = self.Object_dictLookup(annot, c!(b"Contents"), contents, 0);
                                    self.Catalog_readEmbeddedFile(this, fileSpec, value_10);
                                    self.Object_free(contents);
                                }
                                self.Object_free(fileSpec);
                            }
                            self.Object_free(subtype);
                        }
                        self.Object_free(annot);
                        i += 1;
                    }
                }
                self.Object_free(annots);
            }
            self.Object_free(kids);
        }
        self.Object_free(pageNode);
        self.external.c.memory.leave(frame);
    }

    fn Catalog_readPageLabelTree2(&mut self, this: Ptr<Catalog>, node: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let nums = self.external.c.memory.local::<Object>(1);
        let num = self.external.c.memory.local::<Object>(1);
        let labelObj = self.external.c.memory.local::<Object>(1);
        let kids = self.external.c.memory.local::<Object>(1);
        let kid = self.external.c.memory.local::<Object>(1);
        self.Object_init(nums);
        self.Object_init(num);
        self.Object_init(labelObj);
        self.Object_init(kids);
        self.Object_init(kid);
        let mut i: i32 = 0;
        if self.Object_isDict(node) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        let value = self.Object_dictLookup(node, c!(b"Nums"), nums, 0);
        if self.Object_isArray(value) != 0 {
            i = 0;
            while i < self.Object_arrayGetLength(nums) - 1 {
                let value_2 = self.Object_arrayGet(nums, i, num, 0);
                if self.Object_isInt(value_2) != 0 {
                    let value_3 = self.Object_arrayGet(nums, i + 1, labelObj, 0);
                    if self.Object_isDict(value_3) != 0 {
                        let value_4 = self.Object_getInt(num);
                        let value_5 = self.Object_getDict(labelObj);
                        let value_6 = self.PageLabelNode_new(value_4, value_5).cast::<Void>();
                        self.GList_append(self.external.c.memory.get(this.pageLabels()), value_6);
                    }
                    self.Object_free(labelObj);
                }
                self.Object_free(num);
                i += 2;
            }
        }
        self.Object_free(nums);
        let value_7 = self.Object_dictLookup(node, c!(b"Kids"), kids, 0);
        if self.Object_isArray(value_7) != 0 {
            i = 0;
            while i < self.Object_arrayGetLength(kids) {
                self.Object_arrayGet(kids, i, kid, 0);
                self.Catalog_readPageLabelTree2(this, kid);
                self.Object_free(kid);
                i += 1;
            }
        }
        self.Object_free(kids);
        self.external.c.memory.leave(frame);
    }

    fn Catalog_readEmbeddedFile(&mut self, this: Ptr<Catalog>, fileSpec: Ptr<Object>, name1: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let name2 = self.external.c.memory.local::<Object>(1);
        let efObj = self.external.c.memory.local::<Object>(1);
        let streamObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(name2);
        self.Object_init(efObj);
        self.Object_init(streamObj);
        let mut s: Ptr<GString> = Ptr::null();
        let mut name: Ptr<TextString> = Ptr::null();
        if self.Object_isDict(fileSpec) != 0 {
            let value = self.Object_dictLookup(fileSpec, c!(b"UF"), name2, 0);
            if self.Object_isString(value) != 0 {
                let value_2 = self.Object_getString(name2);
                name = self.TextString_new_2(value_2);
            } else {
                self.Object_free(name2);
                let value_3 = self.Object_dictLookup(fileSpec, c!(b"F"), name2, 0);
                if self.Object_isString(value_3) != 0 {
                    let value_4 = self.Object_getString(name2);
                    name = self.TextString_new_2(value_4);
                } else if !name1.is_null() && self.Object_isString(name1) != 0 {
                    let value_5 = self.Object_getString(name1);
                    name = self.TextString_new_2(value_5);
                } else {
                    s = self.GString_new_2(c!(b"?"));
                    name = self.TextString_new_2(s);
                    self.GString_delete(s);
                }
            }
            self.Object_free(name2);
            let value_6 = self.Object_dictLookup(fileSpec, c!(b"EF"), efObj, 0);
            if self.Object_isDict(value_6) != 0 {
                let value_7 = self.Object_dictLookupNF(efObj, c!(b"F"), streamObj);
                if self.Object_isRef(value_7) != 0 {
                    if self.external.c.memory.get(this.embeddedFiles()).is_null() {
                        let value_8 = self.GList_new();
                        self.external.c.memory.set(this.embeddedFiles(), value_8);
                    }
                    let value_9 = self.EmbeddedFile_new(name, streamObj).cast::<Void>();
                    self.GList_append(self.external.c.memory.get(this.embeddedFiles()), value_9);
                } else {
                    self.TextString_delete(name);
                }
                self.Object_free(streamObj);
            } else {
                self.TextString_delete(name);
            }
            self.Object_free(efObj);
        }
        self.external.c.memory.leave(frame);
    }

    fn PageLabelNode_new(&mut self, firstPageA: i32, dict: Ptr<Dict>) -> Ptr<PageLabelNode> {
        let made: Ptr<PageLabelNode> = self.external.c.memory.malloc(24).cast::<PageLabelNode>();
        self.PageLabelNode_init(made, firstPageA, dict);
        made
    }

    fn EmbeddedFile_new(&mut self, nameA: Ptr<TextString>, streamRefA: Ptr<Object>) -> Ptr<EmbeddedFile> {
        let made: Ptr<EmbeddedFile> = self.external.c.memory.malloc(24).cast::<EmbeddedFile>();
        self.EmbeddedFile_init(made, nameA, streamRefA);
        made
    }

    fn PageLabelNode_init(&mut self, this: Ptr<PageLabelNode>, firstPageA: i32, dict: Ptr<Dict>) {
        let frame = self.external.c.memory.enter();
        let prefixObj = self.external.c.memory.local::<Object>(1);
        let styleObj = self.external.c.memory.local::<Object>(1);
        let startObj = self.external.c.memory.local::<Object>(1);
        self.Object_init(prefixObj);
        self.Object_init(styleObj);
        self.Object_init(startObj);
        self.external.c.memory.set(this.firstPage(), firstPageA + 1);
        self.external.c.memory.set(this.lastPage(), -1);
        let value = self.Dict_lookup(dict, c!(b"P"), prefixObj, 0);
        if self.Object_isString(value) != 0 {
            let value_2 = self.Object_getString(prefixObj);
            let value_3 = self.TextString_new_2(value_2);
            self.external.c.memory.set(this.prefix(), value_3);
        } else {
            let value_4 = self.TextString_new();
            self.external.c.memory.set(this.prefix(), value_4);
        }
        self.Object_free(prefixObj);
        self.external.c.memory.set(this.style(), b'\0' as i8);
        let value_5 = self.Dict_lookup(dict, c!(b"S"), styleObj, 0);
        if self.Object_isName(value_5) != 0 {
            let value_6 = self.Object_getName(styleObj);
            if self.external.c.memory.strlen(value_6) == 1 {
                let value_7 = self.Object_getName(styleObj);
                self.external.c.memory.set(this.style(), self.external.c.memory.get(value_7));
            }
        }
        self.Object_free(styleObj);
        self.external.c.memory.set(this.start(), 1);
        let value_8 = self.Dict_lookup(dict, c!(b"St"), startObj, 0);
        if self.Object_isInt(value_8) != 0 {
            let value_9 = self.Object_getInt(startObj);
            self.external.c.memory.set(this.start(), value_9);
        }
        self.Object_free(startObj);
        self.external.c.memory.leave(frame);
    }

    fn EmbeddedFile_init(&mut self, this: Ptr<EmbeddedFile>, nameA: Ptr<TextString>, streamRefA: Ptr<Object>) {
        self.Object_init(this.streamRef());
        self.external.c.memory.set(this.name(), nameA);
        self.Object_copy(streamRefA, this.streamRef());
    }
}
