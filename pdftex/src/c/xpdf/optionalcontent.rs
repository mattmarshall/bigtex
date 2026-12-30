//! From `OptionalContent`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn OptionalContent_drop(&mut self, this: Ptr<OptionalContent>) {
        loop {
            let _list: Ptr<GList> = self.external.c.memory.get(this.ocgs());
            {
                let mut _i: i32 = 0;
                _i = 0;
                while _i < self.GList_getLength(_list) {
                    let value = self.GList_get(_list, _i).cast::<OptionalContentGroup>();
                    self.OptionalContentGroup_delete(value);
                    _i += 1;
                }
                self.GList_delete(_list);
            }
            if !false {
                break;
            }
        }
        self.OCDisplayNode_delete(self.external.c.memory.get(this.display()));
    }

    pub(crate) fn OptionalContent_new(&mut self, doc: Ptr<PDFDoc>) -> Ptr<OptionalContent> {
        let made: Ptr<OptionalContent> = self.external.c.memory.malloc(24).cast::<OptionalContent>();
        self.OptionalContent_init(made, doc);
        made
    }

    fn OptionalContent_init(&mut self, this: Ptr<OptionalContent>, doc: Ptr<PDFDoc>) {
        let frame = self.external.c.memory.enter();
        let ocgList = self.external.c.memory.local::<Object>(1);
        let defView = self.external.c.memory.local::<Object>(1);
        let uad = self.external.c.memory.local::<Object>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let obj4 = self.external.c.memory.local::<Object>(1);
        let ref1 = self.external.c.memory.local::<Ref>(1);
        let mut ocProps: Ptr<Object> = Ptr::null();
        self.Object_init(ocgList);
        self.Object_init(defView);
        self.Object_init(uad);
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        self.Object_init(obj4);
        let mut ocg: Ptr<OptionalContentGroup> = Ptr::null();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let value = self.PDFDoc_getXRef(doc);
        self.external.c.memory.set(this.xref(), value);
        let value_2 = self.GList_new();
        self.external.c.memory.set(this.ocgs(), value_2);
        self.external.c.memory.set(this.display(), Ptr::null());
        let value_3 = self.PDFDoc_getCatalog(doc);
        ocProps = self.Catalog_getOCProperties(value_3);
        if self.Object_isDict(ocProps) != 0 {
            let value_4 = self.Object_dictLookup(ocProps, c!(b"OCGs"), ocgList, 0);
            if self.Object_isArray(value_4) != 0 {
                i = 0;
                while i < self.Object_arrayGetLength(ocgList) {
                    let value_5 = self.Object_arrayGetNF(ocgList, i, obj1);
                    if self.Object_isRef(value_5) != 0 {
                        self.Object_getRef(obj1, ref1);
                        self.Object_fetch(obj1, self.external.c.memory.get(this.xref()), obj2, 0);
                        ocg = self.OptionalContentGroup_parse(ref1, obj2);
                        if !ocg.is_null() {
                            self.GList_append(self.external.c.memory.get(this.ocgs()), ocg.cast::<Void>());
                        }
                        self.Object_free(obj2);
                    }
                    self.Object_free(obj1);
                    i += 1;
                }
                let value_6 = self.Object_dictLookup(ocProps, c!(b"D"), defView, 0);
                if self.Object_isDict(value_6) != 0 {
                    let value_7 = self.Object_dictLookup(defView, c!(b"AS"), obj1, 0);
                    if self.Object_isArray(value_7) != 0 {
                        i = 0;
                        while i < self.Object_arrayGetLength(obj1) {
                            let value_8 = self.Object_arrayGet(obj1, i, uad, 0);
                            if self.Object_isDict(value_8) != 0 {
                                let value_9 = self.Object_dictLookup(uad, c!(b"Event"), obj2, 0);
                                if self.Object_isName_2(value_9, c!(b"View")) != 0 {
                                    let value_10 = self.Object_dictLookup(uad, c!(b"OCGs"), obj3, 0);
                                    if self.Object_isArray(value_10) != 0 {
                                        j = 0;
                                        while j < self.Object_arrayGetLength(obj3) {
                                            let value_11 = self.Object_arrayGetNF(obj3, j, obj4);
                                            if self.Object_isRef(value_11) != 0 {
                                                self.Object_getRef(obj4, ref1);
                                                ocg = self.OptionalContent_findOCG(this, ref1);
                                                if !ocg.is_null() {
                                                    self.OptionalContentGroup_setInViewUsageAppDict(ocg);
                                                }
                                            }
                                            self.Object_free(obj4);
                                            j += 1;
                                        }
                                    }
                                    self.Object_free(obj3);
                                }
                                self.Object_free(obj2);
                            }
                            self.Object_free(uad);
                            i += 1;
                        }
                    }
                    self.Object_free(obj1);
                    let value_12 = self.Object_dictLookup(defView, c!(b"OFF"), obj1, 0);
                    if self.Object_isArray(value_12) != 0 {
                        i = 0;
                        while i < self.Object_arrayGetLength(obj1) {
                            let value_13 = self.Object_arrayGetNF(obj1, i, obj2);
                            if self.Object_isRef(value_13) != 0 {
                                self.Object_getRef(obj2, ref1);
                                ocg = self.OptionalContent_findOCG(this, ref1);
                                if !ocg.is_null() {
                                    self.OptionalContentGroup_setState(ocg, 0);
                                } else {
                                    self.c_error(1, -1, c!(b"Invalid OCG reference in OFF array in default viewing OCCD"), &[]);
                                }
                            }
                            self.Object_free(obj2);
                            i += 1;
                        }
                    }
                    self.Object_free(obj1);
                    i = 0;
                    while i < self.GList_getLength(self.external.c.memory.get(this.ocgs())) {
                        ocg = self.GList_get(self.external.c.memory.get(this.ocgs()), i).cast::<OptionalContentGroup>();
                        if self.OptionalContentGroup_getInViewUsageAppDict(ocg) != 0 && self.OptionalContentGroup_getViewState(ocg) as i32 != 2 {
                            let value_14 = i32::from(self.OptionalContentGroup_getViewState(ocg) as i32 == 0);
                            self.OptionalContentGroup_setState(ocg, value_14);
                        }
                        i += 1;
                    }
                    let value_15 = self.Object_dictLookup(defView, c!(b"Order"), obj1, 0);
                    if self.Object_isArray(value_15) != 0 {
                        let value_16 = self.OCDisplayNode_parse(obj1, this, self.external.c.memory.get(this.xref()), 0);
                        self.external.c.memory.set(this.display(), value_16);
                    }
                    self.Object_free(obj1);
                } else {
                    self.c_error(1, -1, c!(b"Missing or invalid default viewing OCCD"), &[]);
                }
                self.Object_free(defView);
            }
            self.Object_free(ocgList);
        }
        if self.external.c.memory.get(this.display()).is_null() {
            let value_17 = self.OCDisplayNode_new();
            self.external.c.memory.set(this.display(), value_17);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn OptionalContentGroup_drop(&mut self, this: Ptr<OptionalContentGroup>) {
        self.TextString_delete(self.external.c.memory.get(this.name()));
    }

    pub(crate) fn OCDisplayNode_drop(&mut self, this: Ptr<OCDisplayNode>) {
        self.TextString_delete(self.external.c.memory.get(this.name()));
        if !self.external.c.memory.get(this.children()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.children());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value = self.GList_get(_list, _i).cast::<OCDisplayNode>();
                        self.OCDisplayNode_delete(value);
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

    fn OptionalContentGroup_parse(&mut self, refA: Ptr<Ref>, obj: Ptr<Object>) -> Ptr<OptionalContentGroup> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let mut nameA: Ptr<TextString> = Ptr::null();
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        let mut viewStateA: u32 = 0;
        let mut printStateA: u32 = 0;
        if self.Object_isDict(obj) == 0 {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        let value = self.Object_dictLookup(obj, c!(b"Name"), obj1, 0);
        if self.Object_isString(value) == 0 {
            self.c_error(1, -1, c!(b"Missing or invalid Name in OCG"), &[]);
            self.Object_free(obj1);
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        let value_2 = self.Object_getString(obj1);
        nameA = self.TextString_new_2(value_2);
        self.Object_free(obj1);
        printStateA = 2;
        viewStateA = printStateA;
        let value_3 = self.Object_dictLookup(obj, c!(b"Usage"), obj1, 0);
        if self.Object_isDict(value_3) != 0 {
            let value_4 = self.Object_dictLookup(obj1, c!(b"View"), obj2, 0);
            if self.Object_isDict(value_4) != 0 {
                let value_5 = self.Object_dictLookup(obj2, c!(b"ViewState"), obj3, 0);
                if self.Object_isName(value_5) != 0 {
                    if self.Object_isName_2(obj3, c!(b"ON")) != 0 {
                        viewStateA = 0;
                    } else {
                        viewStateA = 1;
                    }
                }
                self.Object_free(obj3);
            }
            self.Object_free(obj2);
            let value_6 = self.Object_dictLookup(obj1, c!(b"Print"), obj2, 0);
            if self.Object_isDict(value_6) != 0 {
                let value_7 = self.Object_dictLookup(obj2, c!(b"PrintState"), obj3, 0);
                if self.Object_isName(value_7) != 0 {
                    if self.Object_isName_2(obj3, c!(b"ON")) != 0 {
                        printStateA = 0;
                    } else {
                        printStateA = 1;
                    }
                }
                self.Object_free(obj3);
            }
            self.Object_free(obj2);
        }
        self.Object_free(obj1);
        let result_3 = self.OptionalContentGroup_new(refA, nameA, viewStateA, printStateA);
        self.external.c.memory.leave(frame);
        result_3
    }

    fn OptionalContent_findOCG(&mut self, this: Ptr<OptionalContent>, ref_: Ptr<Ref>) -> Ptr<OptionalContentGroup> {
        let mut ocg: Ptr<OptionalContentGroup> = Ptr::null();
        let mut i: i32 = 0;
        i = 0;
        while i < self.GList_getLength(self.external.c.memory.get(this.ocgs())) {
            ocg = self.GList_get(self.external.c.memory.get(this.ocgs()), i).cast::<OptionalContentGroup>();
            if self.OptionalContentGroup_matches(ocg, ref_) != 0 {
                return ocg;
            }
            i += 1;
        }
        Ptr::null()
    }

    fn OCDisplayNode_parse(&mut self, obj: Ptr<Object>, oc: Ptr<OptionalContent>, xref: Ptr<XRef>, recursion: i32) -> Ptr<OCDisplayNode> {
        let frame = self.external.c.memory.enter();
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let ref_ = self.external.c.memory.local::<Ref>(1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        let mut ocgA: Ptr<OptionalContentGroup> = Ptr::null();
        let mut node: Ptr<OCDisplayNode> = Ptr::null();
        let mut child: Ptr<OCDisplayNode> = Ptr::null();
        let mut i: i32 = 0;
        if recursion > 50 {
            self.c_error(1, -1, c!(b"Loop detected in optional content order"), &[]);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        if self.Object_isRef(obj) != 0 {
            self.Object_getRef(obj, ref_);
            ocgA = self.OptionalContent_findOCG(oc, ref_);
            if !ocgA.is_null() {
                let result_2 = self.OCDisplayNode_new_3(ocgA);
                self.external.c.memory.leave(frame);
                return result_2;
            }
        }
        self.Object_fetch(obj, xref, obj2, 0);
        if self.Object_isArray(obj2) == 0 {
            self.Object_free(obj2);
            let result_3 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_3;
        }
        i = 0;
        if self.Object_arrayGetLength(obj2) >= 1 {
            let value = self.Object_arrayGet(obj2, 0, obj3, 0);
            if self.Object_isString(value) != 0 {
                let value_2 = self.Object_getString(obj3);
                node = self.OCDisplayNode_new_2(value_2);
                i = 1;
            } else {
                node = self.OCDisplayNode_new();
            }
            self.Object_free(obj3);
        } else {
            node = self.OCDisplayNode_new();
        }
        while i < self.Object_arrayGetLength(obj2) {
            self.Object_arrayGetNF(obj2, i, obj3);
            child = self.OCDisplayNode_parse(obj3, oc, xref, recursion + 1);
            if !child.is_null() {
                if self.external.c.memory.get(child.ocg()).is_null() && self.external.c.memory.get(child.name()).is_null() && self.OCDisplayNode_getNumChildren(node) > 0 {
                    if self.OCDisplayNode_getNumChildren(child) > 0 {
                        let value_3 = self.OCDisplayNode_getNumChildren(node) - 1;
                        let value_4 = self.OCDisplayNode_getChild(node, value_3);
                        let value_5 = self.OCDisplayNode_takeChildren(child);
                        self.OCDisplayNode_addChildren(value_4, value_5);
                    }
                    self.OCDisplayNode_delete(child);
                } else {
                    self.OCDisplayNode_addChild(node, child);
                }
            }
            self.Object_free(obj3);
            i += 1;
        }
        self.Object_free(obj2);
        let result_4 = node;
        self.external.c.memory.leave(frame);
        result_4
    }

    fn OCDisplayNode_new(&mut self) -> Ptr<OCDisplayNode> {
        let made: Ptr<OCDisplayNode> = self.external.c.memory.malloc(32).cast::<OCDisplayNode>();
        self.OCDisplayNode_init(made);
        made
    }

    fn OptionalContentGroup_new(&mut self, refA: Ptr<Ref>, nameA: Ptr<TextString>, viewStateA: u32, printStateA: u32) -> Ptr<OptionalContentGroup> {
        let made: Ptr<OptionalContentGroup> = self.external.c.memory.malloc(32).cast::<OptionalContentGroup>();
        self.OptionalContentGroup_init(made, refA, nameA, viewStateA, printStateA);
        made
    }

    fn OptionalContentGroup_matches(&mut self, this: Ptr<OptionalContentGroup>, refA: Ptr<Ref>) -> i32 {
        i32::from(self.external.c.memory.get(refA.num()) == self.external.c.memory.get(this.ref_().num()) && self.external.c.memory.get(refA.gen_()) == self.external.c.memory.get(this.ref_().gen_()))
    }

    fn OCDisplayNode_new_3(&mut self, ocgA: Ptr<OptionalContentGroup>) -> Ptr<OCDisplayNode> {
        let made: Ptr<OCDisplayNode> = self.external.c.memory.malloc(32).cast::<OCDisplayNode>();
        self.OCDisplayNode_init_3(made, ocgA);
        made
    }

    fn OCDisplayNode_new_2(&mut self, nameA: Ptr<GString>) -> Ptr<OCDisplayNode> {
        let made: Ptr<OCDisplayNode> = self.external.c.memory.malloc(32).cast::<OCDisplayNode>();
        self.OCDisplayNode_init_2(made, nameA);
        made
    }

    fn OCDisplayNode_getNumChildren(&mut self, this: Ptr<OCDisplayNode>) -> i32 {
        if self.external.c.memory.get(this.children()).is_null() {
            return 0;
        }
        self.GList_getLength(self.external.c.memory.get(this.children()))
    }

    fn OCDisplayNode_getChild(&mut self, this: Ptr<OCDisplayNode>, idx: i32) -> Ptr<OCDisplayNode> {
        self.GList_get(self.external.c.memory.get(this.children()), idx).cast::<OCDisplayNode>()
    }

    fn OCDisplayNode_takeChildren(&mut self, this: Ptr<OCDisplayNode>) -> Ptr<GList> {
        let mut childrenA: Ptr<GList> = Ptr::null();
        let mut i: i32 = 0;
        childrenA = self.external.c.memory.get(this.children());
        self.external.c.memory.set(this.children(), Ptr::null());
        i = 0;
        while i < self.GList_getLength(childrenA) {
            let value = self.GList_get(childrenA, i).cast::<OCDisplayNode>();
            self.external.c.memory.set(value.parent(), Ptr::null());
            i += 1;
        }
        childrenA
    }

    fn OCDisplayNode_addChildren(&mut self, this: Ptr<OCDisplayNode>, childrenA: Ptr<GList>) {
        let mut i: i32 = 0;
        if self.external.c.memory.get(this.children()).is_null() {
            let value = self.GList_new();
            self.external.c.memory.set(this.children(), value);
        }
        self.GList_append_2(self.external.c.memory.get(this.children()), childrenA);
        i = 0;
        while i < self.GList_getLength(childrenA) {
            let value_2 = self.GList_get(childrenA, i).cast::<OCDisplayNode>();
            self.external.c.memory.set(value_2.parent(), this);
            i += 1;
        }
        self.GList_delete(childrenA);
    }

    fn OCDisplayNode_addChild(&mut self, this: Ptr<OCDisplayNode>, child: Ptr<OCDisplayNode>) {
        if self.external.c.memory.get(this.children()).is_null() {
            let value = self.GList_new();
            self.external.c.memory.set(this.children(), value);
        }
        self.GList_append(self.external.c.memory.get(this.children()), child.cast::<Void>());
        self.external.c.memory.set(child.parent(), this);
    }

    fn OCDisplayNode_init(&mut self, this: Ptr<OCDisplayNode>) {
        let value = self.TextString_new();
        self.external.c.memory.set(this.name(), value);
        self.external.c.memory.set(this.ocg(), Ptr::null());
        self.external.c.memory.set(this.parent(), Ptr::null());
        self.external.c.memory.set(this.children(), Ptr::null());
    }

    fn OptionalContentGroup_init(&mut self, this: Ptr<OptionalContentGroup>, refA: Ptr<Ref>, nameA: Ptr<TextString>, viewStateA: u32, printStateA: u32) {
        self.external.c.memory.copy(this.ref_(), refA);
        self.external.c.memory.set(this.name(), nameA);
        self.external.c.memory.set(this.viewState(), viewStateA);
        self.external.c.memory.set(this.printState(), printStateA);
        self.external.c.memory.set(this.state(), 1);
        self.external.c.memory.set(this.inViewUsageAppDict(), 0);
    }

    fn OCDisplayNode_init_3(&mut self, this: Ptr<OCDisplayNode>, ocgA: Ptr<OptionalContentGroup>) {
        let value = self.TextString_new_3(self.external.c.memory.get(ocgA.name()));
        self.external.c.memory.set(this.name(), value);
        self.external.c.memory.set(this.ocg(), ocgA);
        self.external.c.memory.set(this.children(), Ptr::null());
    }

    fn OCDisplayNode_init_2(&mut self, this: Ptr<OCDisplayNode>, nameA: Ptr<GString>) {
        let value = self.TextString_new_2(nameA);
        self.external.c.memory.set(this.name(), value);
        self.external.c.memory.set(this.ocg(), Ptr::null());
        self.external.c.memory.set(this.children(), Ptr::null());
    }
}
