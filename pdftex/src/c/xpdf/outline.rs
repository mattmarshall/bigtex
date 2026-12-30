//! From `Outline`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Outline_delete(&mut self, object: Ptr<Outline>) {
        if !object.is_null() {
            self.Outline_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn Outline_drop(&mut self, this: Ptr<Outline>) {
        if !self.external.c.memory.get(this.items()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.items());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value = self.GList_get(_list, _i).cast::<OutlineItem>();
                        self.OutlineItem_delete(value);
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

    pub(crate) fn Outline_new(&mut self, outlineObj: Ptr<Object>, xref: Ptr<XRef>) -> Ptr<Outline> {
        let made: Ptr<Outline> = self.external.c.memory.malloc(8).cast::<Outline>();
        self.Outline_init(made, outlineObj, xref);
        made
    }

    fn OutlineItem_delete(&mut self, object: Ptr<OutlineItem>) {
        if !object.is_null() {
            self.OutlineItem_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn Outline_init(&mut self, this: Ptr<Outline>, outlineObj: Ptr<Object>, xref: Ptr<XRef>) {
        let frame = self.external.c.memory.enter();
        let first = self.external.c.memory.local::<Object>(1);
        let last = self.external.c.memory.local::<Object>(1);
        self.Object_init(first);
        self.Object_init(last);
        self.external.c.memory.set(this.items(), Ptr::null());
        if self.Object_isDict(outlineObj) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.Object_dictLookupNF(outlineObj, c!(b"First"), first);
        self.Object_dictLookupNF(outlineObj, c!(b"Last"), last);
        if self.Object_isRef(first) != 0 && self.Object_isRef(last) != 0 {
            let value = self.OutlineItem_readItemList(first, last, Ptr::null(), xref);
            self.external.c.memory.set(this.items(), value);
        }
        self.Object_free(first);
        self.Object_free(last);
        self.external.c.memory.leave(frame);
    }

    fn OutlineItem_drop(&mut self, this: Ptr<OutlineItem>) {
        self.OutlineItem_close(this);
        if !self.external.c.memory.get(this.title()).is_null() {
            self.TextString_delete(self.external.c.memory.get(this.title()));
        }
        if !self.external.c.memory.get(this.action()).is_null() {
            self.LinkAction_delete(self.external.c.memory.get(this.action()));
        }
        self.Object_free(this.itemRef());
        self.Object_free(this.firstRef());
        self.Object_free(this.lastRef());
        self.Object_free(this.nextRef());
    }

    fn OutlineItem_readItemList(&mut self, firstItemRef: Ptr<Object>, lastItemRef: Ptr<Object>, parentA: Ptr<OutlineItem>, xrefA: Ptr<XRef>) -> Ptr<GList> {
        let frame = self.external.c.memory.enter();
        let temporary = self.external.c.memory.local::<Ref>(1);
        let temporary_2 = self.external.c.memory.local::<Ref>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        let mut items: Ptr<GList> = Ptr::null();
        let mut item: Ptr<OutlineItem> = Ptr::null();
        let mut sibling: Ptr<OutlineItem> = Ptr::null();
        self.Object_init(obj);
        let mut p: Ptr<Object> = Ptr::null();
        let mut ancestor: Ptr<OutlineItem> = Ptr::null();
        let mut i: i32 = 0;
        items = self.GList_new();
        if self.Object_isRef(firstItemRef) == 0 || self.Object_isRef(lastItemRef) == 0 {
            let result = items;
            self.external.c.memory.leave(frame);
            return result;
        }
        p = firstItemRef;
        'repeat: loop {
            let value = self.Object_fetch(p, xrefA, obj, 0);
            if self.Object_isDict(value) == 0 {
                self.Object_free(obj);
                break 'repeat;
            }
            let value_2 = self.Object_getDict(obj);
            item = self.OutlineItem_new(p, value_2, parentA, xrefA);
            self.Object_free(obj);
            ancestor = parentA;
            'repeat_2: while !ancestor.is_null() {
                if self.Object_getRefNum(p) == self.Object_getRefNum(ancestor.itemRef()) && self.Object_getRefGen(p) == self.Object_getRefGen(ancestor.itemRef()) {
                    self.c_error(1, -1, c!(b"Loop detected in outline"), &[]);
                    break 'repeat_2;
                }
                ancestor = self.external.c.memory.get(ancestor.parent());
            }
            if !ancestor.is_null() {
                self.OutlineItem_delete(item);
                break 'repeat;
            }
            i = 0;
            'repeat_3: while i < self.GList_getLength(items) {
                sibling = self.GList_get(items, i).cast::<OutlineItem>();
                if self.Object_getRefNum(p) == self.Object_getRefNum(sibling.itemRef()) && self.Object_getRefGen(p) == self.Object_getRefGen(sibling.itemRef()) {
                    self.c_error(1, -1, c!(b"Loop detected in outline"), &[]);
                    break 'repeat_3;
                }
                i += 1;
            }
            if i < self.GList_getLength(items) {
                self.OutlineItem_delete(item);
                break 'repeat;
            }
            self.GList_append(items, item.cast::<Void>());
            self.Object_getRef(lastItemRef, temporary);
            if self.Object_getRefNum(p) == self.external.c.memory.get(temporary.num()) && {
                self.Object_getRef(lastItemRef, temporary_2);
                self.Object_getRefGen(p) == self.external.c.memory.get(temporary_2.gen_())
            } {
                break 'repeat;
            }
            p = item.nextRef();
            if self.Object_isRef(p) == 0 {
                break 'repeat;
            }
            if p.is_null() {
                break;
            }
        }
        let result_2 = items;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn OutlineItem_close(&mut self, this: Ptr<OutlineItem>) {
        if !self.external.c.memory.get(this.kids()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.kids());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value = self.GList_get(_list, _i).cast::<OutlineItem>();
                        self.OutlineItem_delete(value);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
            self.external.c.memory.set(this.kids(), Ptr::null());
        }
    }

    fn OutlineItem_new(&mut self, itemRefA: Ptr<Object>, dict: Ptr<Dict>, parentA: Ptr<OutlineItem>, xrefA: Ptr<XRef>) -> Ptr<OutlineItem> {
        let made: Ptr<OutlineItem> = self.external.c.memory.malloc(112).cast::<OutlineItem>();
        self.OutlineItem_init(made, itemRefA, dict, parentA, xrefA);
        made
    }

    fn OutlineItem_init(&mut self, this: Ptr<OutlineItem>, itemRefA: Ptr<Object>, dict: Ptr<Dict>, parentA: Ptr<OutlineItem>, xrefA: Ptr<XRef>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        self.Object_init(this.itemRef());
        self.Object_init(this.firstRef());
        self.Object_init(this.lastRef());
        self.Object_init(this.nextRef());
        self.Object_init(obj1);
        self.external.c.memory.set(this.xref(), xrefA);
        self.external.c.memory.set(this.title(), Ptr::null());
        self.external.c.memory.set(this.action(), Ptr::null());
        self.external.c.memory.set(this.kids(), Ptr::null());
        self.external.c.memory.set(this.parent(), parentA);
        let value = self.Dict_lookup(dict, c!(b"Title"), obj1, 0);
        if self.Object_isString(value) != 0 {
            let value_2 = self.Object_getString(obj1);
            let value_3 = self.TextString_new_2(value_2);
            self.external.c.memory.set(this.title(), value_3);
        }
        self.Object_free(obj1);
        let value_4 = self.Dict_lookup(dict, c!(b"Dest"), obj1, 0);
        if self.Object_isNull(value_4) == 0 {
            let value_5 = self.LinkAction_parseDest(obj1);
            self.external.c.memory.set(this.action(), value_5);
        } else {
            self.Object_free(obj1);
            let value_6 = self.Dict_lookup(dict, c!(b"A"), obj1, 0);
            if self.Object_isNull(value_6) == 0 {
                let value_7 = self.LinkAction_parseAction(obj1, Ptr::null());
                self.external.c.memory.set(this.action(), value_7);
            }
        }
        self.Object_free(obj1);
        self.Object_copy(itemRefA, this.itemRef());
        self.Dict_lookupNF(dict, c!(b"First"), this.firstRef());
        self.Dict_lookupNF(dict, c!(b"Last"), this.lastRef());
        self.Dict_lookupNF(dict, c!(b"Next"), this.nextRef());
        self.external.c.memory.set(this.startsOpen(), 0);
        let value_8 = self.Dict_lookup(dict, c!(b"Count"), obj1, 0);
        if self.Object_isInt(value_8) != 0 {
            if self.Object_getInt(obj1) > 0 {
                self.external.c.memory.set(this.startsOpen(), 1);
            }
        }
        self.Object_free(obj1);
        self.external.c.memory.set(this.pageNum(), -1);
        self.external.c.memory.leave(frame);
    }
}
