//! From `Link`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn LinkDest_new(&mut self, a: Ptr<Array>) -> Ptr<LinkDest> {
        let made: Ptr<LinkDest> = self.external.c.memory.malloc(72).cast::<LinkDest>();
        self.LinkDest_init(made, a);
        made
    }

    fn LinkDest_init(&mut self, this: Ptr<LinkDest>, a: Ptr<Array>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj1);
        self.Object_init(obj2);
        let value = 0.0;
        self.external.c.memory.set(this.zoom(), value);
        let value_2 = value;
        self.external.c.memory.set(this.top(), value_2);
        let value_3 = value_2;
        self.external.c.memory.set(this.right(), value_3);
        let value_4 = value_3;
        self.external.c.memory.set(this.bottom(), value_4);
        self.external.c.memory.set(this.left(), value_4);
        self.external.c.memory.set(this.ok(), 0);
        if self.Array_getLength(a) < 2 {
            self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
            self.external.c.memory.leave(frame);
            return;
        }
        self.Array_getNF(a, 0, obj1);
        'err2: {
            if self.Object_isInt(obj1) != 0 {
                let value_5 = self.Object_getInt(obj1) + 1;
                self.external.c.memory.set(this.either().pageNum(), value_5);
                self.external.c.memory.set(this.pageIsRef(), 0);
            } else if self.Object_isRef(obj1) != 0 {
                let value_6 = self.Object_getRefNum(obj1);
                self.external.c.memory.set(this.either().pageRef().num(), value_6);
                let value_7 = self.Object_getRefGen(obj1);
                self.external.c.memory.set(this.either().pageRef().gen_(), value_7);
                self.external.c.memory.set(this.pageIsRef(), 1);
            } else {
                self.c_error(0, -1, c!(b"Bad annotation destination"), &[]);
                break 'err2;
            }
            self.Object_free(obj1);
            self.Array_get(a, 1, obj1, 0);
            'err1: {
                if self.Object_isName_2(obj1, c!(b"XYZ")) != 0 {
                    self.external.c.memory.set(this.kind(), 0);
                    if self.Array_getLength(a) < 3 {
                        self.external.c.memory.set(this.changeLeft(), 0);
                    } else {
                        self.Array_get(a, 2, obj2, 0);
                        if self.Object_isNull(obj2) != 0 {
                            self.external.c.memory.set(this.changeLeft(), 0);
                        } else if self.Object_isNum(obj2) != 0 {
                            self.external.c.memory.set(this.changeLeft(), 1);
                            let value_8 = self.Object_getNum(obj2);
                            self.external.c.memory.set(this.left(), value_8);
                        } else {
                            self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                            break 'err1;
                        }
                        self.Object_free(obj2);
                    }
                    if self.Array_getLength(a) < 4 {
                        self.external.c.memory.set(this.changeTop(), 0);
                    } else {
                        self.Array_get(a, 3, obj2, 0);
                        if self.Object_isNull(obj2) != 0 {
                            self.external.c.memory.set(this.changeTop(), 0);
                        } else if self.Object_isNum(obj2) != 0 {
                            self.external.c.memory.set(this.changeTop(), 1);
                            let value_9 = self.Object_getNum(obj2);
                            self.external.c.memory.set(this.top(), value_9);
                        } else {
                            self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                            break 'err1;
                        }
                        self.Object_free(obj2);
                    }
                    if self.Array_getLength(a) < 5 {
                        self.external.c.memory.set(this.changeZoom(), 0);
                    } else {
                        self.Array_get(a, 4, obj2, 0);
                        if self.Object_isNull(obj2) != 0 {
                            self.external.c.memory.set(this.changeZoom(), 0);
                        } else if self.Object_isNum(obj2) != 0 {
                            self.external.c.memory.set(this.changeZoom(), 1);
                            let value_10 = self.Object_getNum(obj2);
                            self.external.c.memory.set(this.zoom(), value_10);
                        } else {
                            self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                            break 'err1;
                        }
                        self.Object_free(obj2);
                    }
                } else if self.Object_isName_2(obj1, c!(b"Fit")) != 0 {
                    if self.Array_getLength(a) < 2 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 1);
                } else if self.Object_isName_2(obj1, c!(b"FitH")) != 0 {
                    if self.Array_getLength(a) < 3 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 2);
                    let value_11 = self.Array_get(a, 2, obj2, 0);
                    if self.Object_isNum(value_11) != 0 {
                        let value_12 = self.Object_getNum(obj2);
                        self.external.c.memory.set(this.top(), value_12);
                        self.external.c.memory.set(this.changeTop(), 1);
                    } else if self.Object_isNull(obj2) != 0 {
                        self.external.c.memory.set(this.changeTop(), 0);
                    } else {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    self.Object_free(obj2);
                } else if self.Object_isName_2(obj1, c!(b"FitV")) != 0 {
                    if self.Array_getLength(a) < 3 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 3);
                    let value_13 = self.Array_get(a, 2, obj2, 0);
                    if self.Object_isNum(value_13) != 0 {
                        let value_14 = self.Object_getNum(obj2);
                        self.external.c.memory.set(this.left(), value_14);
                        self.external.c.memory.set(this.changeLeft(), 1);
                    } else if self.Object_isNull(obj2) != 0 {
                        self.external.c.memory.set(this.changeLeft(), 0);
                    } else {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    self.Object_free(obj2);
                } else if self.Object_isName_2(obj1, c!(b"FitR")) != 0 {
                    if self.Array_getLength(a) < 6 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 4);
                    let value_15 = self.Array_get(a, 2, obj2, 0);
                    if self.Object_isNum(value_15) != 0 {
                        let value_16 = self.Object_getNum(obj2);
                        self.external.c.memory.set(this.left(), value_16);
                    } else {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    self.Object_free(obj2);
                    let value_17 = self.Array_get(a, 3, obj2, 0);
                    if self.Object_isNum(value_17) == 0 {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    let value_18 = self.Object_getNum(obj2);
                    self.external.c.memory.set(this.bottom(), value_18);
                    self.Object_free(obj2);
                    let value_19 = self.Array_get(a, 4, obj2, 0);
                    if self.Object_isNum(value_19) == 0 {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    let value_20 = self.Object_getNum(obj2);
                    self.external.c.memory.set(this.right(), value_20);
                    self.Object_free(obj2);
                    let value_21 = self.Array_get(a, 5, obj2, 0);
                    if self.Object_isNum(value_21) == 0 {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    let value_22 = self.Object_getNum(obj2);
                    self.external.c.memory.set(this.top(), value_22);
                    self.Object_free(obj2);
                } else if self.Object_isName_2(obj1, c!(b"FitB")) != 0 {
                    if self.Array_getLength(a) < 2 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 5);
                } else if self.Object_isName_2(obj1, c!(b"FitBH")) != 0 {
                    if self.Array_getLength(a) < 3 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 6);
                    let value_23 = self.Array_get(a, 2, obj2, 0);
                    if self.Object_isNum(value_23) != 0 {
                        let value_24 = self.Object_getNum(obj2);
                        self.external.c.memory.set(this.top(), value_24);
                        self.external.c.memory.set(this.changeTop(), 1);
                    } else if self.Object_isNull(obj2) != 0 {
                        self.external.c.memory.set(this.changeTop(), 0);
                    } else {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    self.Object_free(obj2);
                } else if self.Object_isName_2(obj1, c!(b"FitBV")) != 0 {
                    if self.Array_getLength(a) < 3 {
                        self.c_error(0, -1, c!(b"Annotation destination array is too short"), &[]);
                        break 'err2;
                    }
                    self.external.c.memory.set(this.kind(), 7);
                    let value_25 = self.Array_get(a, 2, obj2, 0);
                    if self.Object_isNum(value_25) != 0 {
                        let value_26 = self.Object_getNum(obj2);
                        self.external.c.memory.set(this.left(), value_26);
                        self.external.c.memory.set(this.changeLeft(), 1);
                    } else if self.Object_isNull(obj2) != 0 {
                        self.external.c.memory.set(this.changeLeft(), 0);
                    } else {
                        self.c_error(0, -1, c!(b"Bad annotation destination position"), &[]);
                        self.external.c.memory.set(this.kind(), 1);
                    }
                    self.Object_free(obj2);
                } else {
                    self.c_error(0, -1, c!(b"Unknown annotation destination type"), &[]);
                    break 'err2;
                }
                self.Object_free(obj1);
                self.external.c.memory.set(this.ok(), 1);
                self.external.c.memory.leave(frame);
                return;
            }
            self.Object_free(obj2);
        }
        self.Object_free(obj1);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn LinkAction_parseDest(&mut self, obj: Ptr<Object>) -> Ptr<LinkAction> {
        let mut action: Ptr<LinkAction> = Ptr::null();
        action = self.LinkGoTo_new(obj).cast::<LinkAction>();
        if self.LinkAction_isOk_virtual(action) == 0 {
            self.LinkAction_delete(action);
            return Ptr::null();
        }
        action
    }

    pub(crate) fn LinkAction_parseAction(&mut self, obj: Ptr<Object>, baseURI: Ptr<GString>) -> Ptr<LinkAction> {
        let frame = self.external.c.memory.enter();
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let obj4 = self.external.c.memory.local::<Object>(1);
        let obj5 = self.external.c.memory.local::<Object>(1);
        let mut action: Ptr<LinkAction> = Ptr::null();
        self.Object_init(obj2);
        self.Object_init(obj3);
        self.Object_init(obj4);
        self.Object_init(obj5);
        if self.Object_isDict(obj) == 0 {
            self.c_error(0, -1, c!(b"Bad annotation action"), &[]);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        self.Object_dictLookup(obj, c!(b"S"), obj2, 0);
        if self.Object_isName_2(obj2, c!(b"GoTo")) != 0 {
            self.Object_dictLookup(obj, c!(b"D"), obj3, 0);
            action = self.LinkGoTo_new(obj3).cast::<LinkAction>();
            self.Object_free(obj3);
        } else if self.Object_isName_2(obj2, c!(b"GoToR")) != 0 {
            self.Object_dictLookup(obj, c!(b"F"), obj3, 0);
            self.Object_dictLookup(obj, c!(b"D"), obj4, 0);
            action = self.LinkGoToR_new(obj3, obj4).cast::<LinkAction>();
            self.Object_free(obj3);
            self.Object_free(obj4);
        } else if self.Object_isName_2(obj2, c!(b"Launch")) != 0 {
            action = self.LinkLaunch_new(obj).cast::<LinkAction>();
        } else if self.Object_isName_2(obj2, c!(b"URI")) != 0 {
            self.Object_dictLookup(obj, c!(b"URI"), obj3, 0);
            action = self.LinkURI_new(obj3, baseURI).cast::<LinkAction>();
            self.Object_free(obj3);
        } else if self.Object_isName_2(obj2, c!(b"Named")) != 0 {
            self.Object_dictLookup(obj, c!(b"N"), obj3, 0);
            action = self.LinkNamed_new(obj3).cast::<LinkAction>();
            self.Object_free(obj3);
        } else if self.Object_isName_2(obj2, c!(b"Movie")) != 0 {
            self.Object_dictLookupNF(obj, c!(b"Annot"), obj3);
            self.Object_dictLookup(obj, c!(b"T"), obj4, 0);
            action = self.LinkMovie_new(obj3, obj4).cast::<LinkAction>();
            self.Object_free(obj3);
            self.Object_free(obj4);
        } else if self.Object_isName_2(obj2, c!(b"JavaScript")) != 0 {
            self.Object_dictLookup(obj, c!(b"JS"), obj3, 0);
            action = self.LinkJavaScript_new(obj3).cast::<LinkAction>();
            self.Object_free(obj3);
        } else if self.Object_isName_2(obj2, c!(b"SubmitForm")) != 0 {
            self.Object_dictLookup(obj, c!(b"F"), obj3, 0);
            self.Object_dictLookup(obj, c!(b"Fields"), obj4, 0);
            self.Object_dictLookup(obj, c!(b"Flags"), obj5, 0);
            action = self.LinkSubmitForm_new(obj3, obj4, obj5).cast::<LinkAction>();
            self.Object_free(obj3);
            self.Object_free(obj4);
            self.Object_free(obj5);
        } else if self.Object_isName_2(obj2, c!(b"Hide")) != 0 {
            self.Object_dictLookupNF(obj, c!(b"T"), obj3);
            self.Object_dictLookup(obj, c!(b"H"), obj4, 0);
            action = self.LinkHide_new(obj3, obj4).cast::<LinkAction>();
            self.Object_free(obj3);
            self.Object_free(obj4);
        } else if self.Object_isName(obj2) != 0 {
            let value = self.Object_getName(obj2);
            action = self.LinkUnknown_new(value).cast::<LinkAction>();
        } else {
            self.c_error(0, -1, c!(b"Bad annotation action"), &[]);
            action = Ptr::null();
        }
        self.Object_free(obj2);
        if !action.is_null() && self.LinkAction_isOk_virtual(action) == 0 {
            self.LinkAction_delete(action);
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        let result_3 = action;
        self.external.c.memory.leave(frame);
        result_3
    }

    pub(crate) fn LinkGoTo_drop(&mut self, this: Ptr<LinkGoTo>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 22);
        if !self.external.c.memory.get(this.dest()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(this.dest()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.namedDest()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.namedDest()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkGoTo_new(&mut self, destObj: Ptr<Object>) -> Ptr<LinkGoTo> {
        let made: Ptr<LinkGoTo> = self.external.c.memory.malloc(24).cast::<LinkGoTo>();
        self.LinkGoTo_init(made, destObj);
        made
    }

    pub(crate) fn LinkGoToR_drop(&mut self, this: Ptr<LinkGoToR>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 23);
        if !self.external.c.memory.get(this.fileName()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.fileName()));
        }
        if !self.external.c.memory.get(this.dest()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(this.dest()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.namedDest()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.namedDest()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkGoToR_new(&mut self, fileSpecObj: Ptr<Object>, destObj: Ptr<Object>) -> Ptr<LinkGoToR> {
        let made: Ptr<LinkGoToR> = self.external.c.memory.malloc(32).cast::<LinkGoToR>();
        self.LinkGoToR_init(made, fileSpecObj, destObj);
        made
    }

    pub(crate) fn LinkLaunch_drop(&mut self, this: Ptr<LinkLaunch>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 24);
        if !self.external.c.memory.get(this.fileName()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.fileName()));
        }
        if !self.external.c.memory.get(this.params()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.params()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkLaunch_new(&mut self, actionObj: Ptr<Object>) -> Ptr<LinkLaunch> {
        let made: Ptr<LinkLaunch> = self.external.c.memory.malloc(24).cast::<LinkLaunch>();
        self.LinkLaunch_init(made, actionObj);
        made
    }

    pub(crate) fn LinkURI_drop(&mut self, this: Ptr<LinkURI>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 25);
        if !self.external.c.memory.get(this.uri()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.uri()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkURI_new(&mut self, uriObj: Ptr<Object>, baseURI: Ptr<GString>) -> Ptr<LinkURI> {
        let made: Ptr<LinkURI> = self.external.c.memory.malloc(16).cast::<LinkURI>();
        self.LinkURI_init(made, uriObj, baseURI);
        made
    }

    pub(crate) fn LinkNamed_drop(&mut self, this: Ptr<LinkNamed>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 26);
        if !self.external.c.memory.get(this.name()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.name()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkNamed_new(&mut self, nameObj: Ptr<Object>) -> Ptr<LinkNamed> {
        let made: Ptr<LinkNamed> = self.external.c.memory.malloc(16).cast::<LinkNamed>();
        self.LinkNamed_init(made, nameObj);
        made
    }

    pub(crate) fn LinkMovie_drop(&mut self, this: Ptr<LinkMovie>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 27);
        if !self.external.c.memory.get(this.title()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.title()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkMovie_new(&mut self, annotObj: Ptr<Object>, titleObj: Ptr<Object>) -> Ptr<LinkMovie> {
        let made: Ptr<LinkMovie> = self.external.c.memory.malloc(24).cast::<LinkMovie>();
        self.LinkMovie_init(made, annotObj, titleObj);
        made
    }

    pub(crate) fn LinkJavaScript_drop(&mut self, this: Ptr<LinkJavaScript>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 28);
        if !self.external.c.memory.get(this.js()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.js()));
        }
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkJavaScript_new(&mut self, jsObj: Ptr<Object>) -> Ptr<LinkJavaScript> {
        let made: Ptr<LinkJavaScript> = self.external.c.memory.malloc(16).cast::<LinkJavaScript>();
        self.LinkJavaScript_init(made, jsObj);
        made
    }

    pub(crate) fn LinkSubmitForm_drop(&mut self, this: Ptr<LinkSubmitForm>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 29);
        if !self.external.c.memory.get(this.url()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.url()));
        }
        self.Object_free(this.fields());
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkSubmitForm_new(&mut self, urlObj: Ptr<Object>, fieldsObj: Ptr<Object>, flagsObj: Ptr<Object>) -> Ptr<LinkSubmitForm> {
        let made: Ptr<LinkSubmitForm> = self.external.c.memory.malloc(40).cast::<LinkSubmitForm>();
        self.LinkSubmitForm_init(made, urlObj, fieldsObj, flagsObj);
        made
    }

    pub(crate) fn LinkHide_drop(&mut self, this: Ptr<LinkHide>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 30);
        self.Object_free(this.fields());
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkHide_new(&mut self, fieldsObj: Ptr<Object>, hideFlagObj: Ptr<Object>) -> Ptr<LinkHide> {
        let made: Ptr<LinkHide> = self.external.c.memory.malloc(32).cast::<LinkHide>();
        self.LinkHide_init(made, fieldsObj, hideFlagObj);
        made
    }

    pub(crate) fn LinkUnknown_drop(&mut self, this: Ptr<LinkUnknown>) {
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 31);
        self.GString_delete(self.external.c.memory.get(this.action()));
        self.LinkAction_drop(this.cast::<LinkAction>());
    }

    fn LinkUnknown_new(&mut self, actionA: Ptr<i8>) -> Ptr<LinkUnknown> {
        let made: Ptr<LinkUnknown> = self.external.c.memory.malloc(16).cast::<LinkUnknown>();
        self.LinkUnknown_init(made, actionA);
        made
    }

    fn LinkGoTo_init(&mut self, this: Ptr<LinkGoTo>, destObj: Ptr<Object>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 22);
        self.external.c.memory.set(this.dest(), Ptr::null());
        self.external.c.memory.set(this.namedDest(), Ptr::null());
        if self.Object_isName(destObj) != 0 {
            let value = self.Object_getName(destObj);
            let value_2 = self.GString_new_2(value);
            self.external.c.memory.set(this.namedDest(), value_2);
        } else if self.Object_isString(destObj) != 0 {
            let value_3 = self.Object_getString(destObj);
            let value_4 = self.GString_copy(value_3);
            self.external.c.memory.set(this.namedDest(), value_4);
        } else if self.Object_isArray(destObj) != 0 {
            let value_5 = self.Object_getArray(destObj);
            let value_6 = self.LinkDest_new(value_5);
            self.external.c.memory.set(this.dest(), value_6);
            if self.LinkDest_isOk(self.external.c.memory.get(this.dest())) == 0 {
                self.external.c.memory.free(self.external.c.memory.get(this.dest()).cast::<Void>());
                self.external.c.memory.set(this.dest(), Ptr::null());
            }
        } else {
            self.c_error(0, -1, c!(b"Illegal annotation destination"), &[]);
        }
    }

    fn LinkGoToR_init(&mut self, this: Ptr<LinkGoToR>, fileSpecObj: Ptr<Object>, destObj: Ptr<Object>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 23);
        self.external.c.memory.set(this.dest(), Ptr::null());
        self.external.c.memory.set(this.namedDest(), Ptr::null());
        let value = self.LinkAction_getFileSpecName(fileSpecObj);
        self.external.c.memory.set(this.fileName(), value);
        if self.Object_isName(destObj) != 0 {
            let value_2 = self.Object_getName(destObj);
            let value_3 = self.GString_new_2(value_2);
            self.external.c.memory.set(this.namedDest(), value_3);
        } else if self.Object_isString(destObj) != 0 {
            let value_4 = self.Object_getString(destObj);
            let value_5 = self.GString_copy(value_4);
            self.external.c.memory.set(this.namedDest(), value_5);
        } else if self.Object_isArray(destObj) != 0 {
            let value_6 = self.Object_getArray(destObj);
            let value_7 = self.LinkDest_new(value_6);
            self.external.c.memory.set(this.dest(), value_7);
            if self.LinkDest_isOk(self.external.c.memory.get(this.dest())) == 0 {
                self.external.c.memory.free(self.external.c.memory.get(this.dest()).cast::<Void>());
                self.external.c.memory.set(this.dest(), Ptr::null());
            }
        } else {
            self.c_error(0, -1, c!(b"Illegal annotation destination"), &[]);
        }
    }

    fn LinkLaunch_init(&mut self, this: Ptr<LinkLaunch>, actionObj: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 24);
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.external.c.memory.set(this.fileName(), Ptr::null());
        self.external.c.memory.set(this.params(), Ptr::null());
        if self.Object_isDict(actionObj) != 0 {
            let value = self.Object_dictLookup(actionObj, c!(b"F"), obj1, 0);
            if self.Object_isNull(value) == 0 {
                let value_2 = self.LinkAction_getFileSpecName(obj1);
                self.external.c.memory.set(this.fileName(), value_2);
            } else {
                self.Object_free(obj1);
                let value_3 = self.Object_dictLookup(actionObj, c!(b"Unix"), obj1, 0);
                if self.Object_isDict(value_3) != 0 {
                    self.Object_dictLookup(obj1, c!(b"F"), obj2, 0);
                    let value_4 = self.LinkAction_getFileSpecName(obj2);
                    self.external.c.memory.set(this.fileName(), value_4);
                    self.Object_free(obj2);
                    let value_5 = self.Object_dictLookup(obj1, c!(b"P"), obj2, 0);
                    if self.Object_isString(value_5) != 0 {
                        let value_6 = self.Object_getString(obj2);
                        let value_7 = self.GString_copy(value_6);
                        self.external.c.memory.set(this.params(), value_7);
                    }
                    self.Object_free(obj2);
                } else {
                    self.c_error(0, -1, c!(b"Bad launch-type link action"), &[]);
                }
            }
            self.Object_free(obj1);
        }
        self.external.c.memory.leave(frame);
    }

    fn LinkURI_init(&mut self, this: Ptr<LinkURI>, uriObj: Ptr<Object>, baseURI: Ptr<GString>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 25);
        let mut uri2: Ptr<GString> = Ptr::null();
        let mut n: i32 = 0;
        let mut c: i8 = 0;
        self.external.c.memory.set(this.uri(), Ptr::null());
        if self.Object_isString(uriObj) != 0 {
            uri2 = self.Object_getString(uriObj);
            let value = self.GString_getCString(uri2);
            n = self.external.c.memory.strcspn(value, c!(b"/:")) as i32;
            if n < self.GString_getLength(uri2) && self.GString_getChar(uri2, n) as i32 == b':' as i32 {
                let value_2 = self.GString_copy(uri2);
                self.external.c.memory.set(this.uri(), value_2);
            } else if self.GString_cmpN_2(uri2, c!(b"www."), 4) == 0 {
                let value_3 = self.GString_new_2(c!(b"http://"));
                self.external.c.memory.set(this.uri(), value_3);
                self.GString_append_2(self.external.c.memory.get(this.uri()), uri2);
            } else if !baseURI.is_null() {
                let value_4 = self.GString_copy(baseURI);
                self.external.c.memory.set(this.uri(), value_4);
                let value_5 = self.GString_getLength(self.external.c.memory.get(this.uri())) - 1;
                c = self.GString_getChar(self.external.c.memory.get(this.uri()), value_5);
                if c as i32 != b'/' as i32 && c as i32 != b'?' as i32 {
                    self.GString_append(self.external.c.memory.get(this.uri()), b'/' as i8);
                }
                if self.GString_getChar(uri2, 0) as i32 == b'/' as i32 {
                    let value_6 = self.GString_getCString(uri2);
                    let value_7 = self.GString_getLength(uri2) - 1;
                    self.GString_append_4(self.external.c.memory.get(this.uri()), value_6.at(1), value_7);
                } else {
                    self.GString_append_2(self.external.c.memory.get(this.uri()), uri2);
                }
            } else {
                let value_8 = self.GString_copy(uri2);
                self.external.c.memory.set(this.uri(), value_8);
            }
        } else {
            self.c_error(0, -1, c!(b"Illegal URI-type link"), &[]);
        }
    }

    fn LinkNamed_init(&mut self, this: Ptr<LinkNamed>, nameObj: Ptr<Object>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 26);
        self.external.c.memory.set(this.name(), Ptr::null());
        if self.Object_isName(nameObj) != 0 {
            let value = self.Object_getName(nameObj);
            let value_2 = self.GString_new_2(value);
            self.external.c.memory.set(this.name(), value_2);
        }
    }

    fn LinkMovie_init(&mut self, this: Ptr<LinkMovie>, annotObj: Ptr<Object>, titleObj: Ptr<Object>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 27);
        self.external.c.memory.set(this.annotRef().num(), -1);
        self.external.c.memory.set(this.title(), Ptr::null());
        if self.Object_isRef(annotObj) != 0 {
            self.Object_getRef(annotObj, this.annotRef());
        } else if self.Object_isString(titleObj) != 0 {
            let value = self.Object_getString(titleObj);
            let value_2 = self.GString_copy(value);
            self.external.c.memory.set(this.title(), value_2);
        } else {
            self.c_error(1, -1, c!(b"Movie action is missing both the Annot and T keys"), &[]);
        }
    }

    fn LinkJavaScript_init(&mut self, this: Ptr<LinkJavaScript>, jsObj: Ptr<Object>) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(4096);
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 28);
        let mut n: i32 = 0;
        if self.Object_isString(jsObj) != 0 {
            let value = self.Object_getString(jsObj);
            let value_2 = self.GString_copy(value);
            self.external.c.memory.set(this.js(), value_2);
        } else if self.Object_isStream(jsObj) != 0 {
            let value_3 = self.GString_new();
            self.external.c.memory.set(this.js(), value_3);
            self.Object_streamReset(jsObj);
            while {
                let value_4 = self.Object_getStream(jsObj);
                n = self.Stream_getBlock_virtual(value_4, buf, 4096);
                n > 0
            } {
                self.GString_append_4(self.external.c.memory.get(this.js()), buf, n);
            }
            self.Object_streamClose(jsObj);
        } else {
            self.c_error(1, -1, c!(b"JavaScript action JS key is wrong type"), &[]);
            self.external.c.memory.set(this.js(), Ptr::null());
        }
        self.external.c.memory.leave(frame);
    }

    fn LinkSubmitForm_init(&mut self, this: Ptr<LinkSubmitForm>, urlObj: Ptr<Object>, fieldsObj: Ptr<Object>, flagsObj: Ptr<Object>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 29);
        self.Object_init(this.fields());
        if self.Object_isString(urlObj) != 0 {
            let value = self.Object_getString(urlObj);
            let value_2 = self.GString_copy(value);
            self.external.c.memory.set(this.url(), value_2);
        } else {
            self.c_error(1, -1, c!(b"SubmitForm action URL is wrong type"), &[]);
            self.external.c.memory.set(this.url(), Ptr::null());
        }
        if self.Object_isArray(fieldsObj) != 0 {
            self.Object_copy(fieldsObj, this.fields());
        } else {
            if self.Object_isNull(fieldsObj) == 0 {
                self.c_error(1, -1, c!(b"SubmitForm action Fields value is wrong type"), &[]);
            }
            self.Object_initNull(this.fields());
        }
        if self.Object_isInt(flagsObj) != 0 {
            let value_3 = self.Object_getInt(flagsObj);
            self.external.c.memory.set(this.flags(), value_3);
        } else {
            if self.Object_isNull(flagsObj) == 0 {
                self.c_error(1, -1, c!(b"SubmitForm action Flags value is wrong type"), &[]);
            }
            self.external.c.memory.set(this.flags(), 0);
        }
    }

    fn LinkHide_init(&mut self, this: Ptr<LinkHide>, fieldsObj: Ptr<Object>, hideFlagObj: Ptr<Object>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 30);
        self.Object_init(this.fields());
        if self.Object_isRef(fieldsObj) != 0 || self.Object_isString(fieldsObj) != 0 || self.Object_isArray(fieldsObj) != 0 {
            self.Object_copy(fieldsObj, this.fields());
        } else {
            self.c_error(1, -1, c!(b"Hide action T value is wrong type"), &[]);
            self.Object_initNull(this.fields());
        }
        if self.Object_isBool(hideFlagObj) != 0 {
            let value = self.Object_getBool(hideFlagObj);
            self.external.c.memory.set(this.hideFlag(), value);
        } else {
            self.c_error(1, -1, c!(b"Hide action H value is wrong type"), &[]);
            self.external.c.memory.set(this.hideFlag(), 0);
        }
    }

    fn LinkUnknown_init(&mut self, this: Ptr<LinkUnknown>, actionA: Ptr<i8>) {
        self.LinkAction_init_2(this.cast::<LinkAction>());
        self.external.c.memory.set(this.cast::<LinkAction>().class(), 31);
        let value = self.GString_new_2(actionA);
        self.external.c.memory.set(this.action(), value);
    }

    fn LinkAction_init_2(&mut self, this: Ptr<LinkAction>) {
        self.external.c.memory.set(this.class(), 21);
    }

    fn LinkAction_getFileSpecName(&mut self, fileSpecObj: Ptr<Object>) -> Ptr<GString> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let mut name: Ptr<GString> = Ptr::null();
        self.Object_init(obj1);
        name = Ptr::null();
        if self.Object_isString(fileSpecObj) != 0 {
            let value = self.Object_getString(fileSpecObj);
            name = self.GString_copy(value);
        } else if self.Object_isDict(fileSpecObj) != 0 {
            let value_2 = self.Object_dictLookup(fileSpecObj, c!(b"Unix"), obj1, 0);
            if self.Object_isString(value_2) == 0 {
                self.Object_free(obj1);
                self.Object_dictLookup(fileSpecObj, c!(b"F"), obj1, 0);
            }
            if self.Object_isString(obj1) != 0 {
                let value_3 = self.Object_getString(obj1);
                name = self.GString_copy(value_3);
            } else {
                self.c_error(0, -1, c!(b"Illegal file spec in link"), &[]);
            }
            self.Object_free(obj1);
        } else {
            self.c_error(0, -1, c!(b"Illegal file spec in link"), &[]);
        }
        if !name.is_null() {

        }
        let result = name;
        self.external.c.memory.leave(frame);
        result
    }
}
