//! From `XRef`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn XRef_fetch(&mut self, this: Ptr<XRef>, num: i32, gen_: i32, obj: Ptr<Object>, recursion: i32) -> Ptr<Object> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let obj3 = self.external.c.memory.local::<Object>(1);
        let tmp = self.external.c.memory.local::<XRefCacheEntry>(1);
        let mut e: Ptr<XRefEntry> = Ptr::null();
        let mut parser: Ptr<Parser> = Ptr::null();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.Object_init(obj3);
        self.XRefCacheEntry_init_3(tmp);
        'err: {
            if num < 0 || num >= self.external.c.memory.get(this.size()) {
                break 'err;
            }
            if self.external.c.memory.get(this.cache().num()) == num && self.external.c.memory.get(this.cache().gen_()) == gen_ {
                self.Object_copy(this.cache().obj(), obj);
                let result = obj;
                self.external.c.memory.leave(frame);
                return result;
            }
            i = 1;
            while i < 16 {
                if self.external.c.memory.get(this.cache().at(i).num()) == num && self.external.c.memory.get(this.cache().at(i).gen_()) == gen_ {
                    self.external.c.memory.copy(tmp, this.cache().at(i));
                    j = i;
                    while j > 0 {
                        self.external.c.memory.copy(this.cache().at(j), this.cache().at(j - 1));
                        j -= 1;
                    }
                    self.external.c.memory.copy(this.cache(), tmp);
                    self.Object_copy(this.cache().obj(), obj);
                    let result_2 = obj;
                    self.external.c.memory.leave(frame);
                    return result_2;
                }
                i += 1;
            }
            e = self.external.c.memory.get(this.entries()).at(num);
            match self.external.c.memory.get(e.type_()) as i32 {
                1 => {
                    if self.external.c.memory.get(e.gen_()) != gen_ {
                        break 'err;
                    }
                    self.Object_initNull(obj1);
                    let value = self.BaseStream_makeSubStream_virtual(self.external.c.memory.get(this.str()), self.external.c.memory.get(this.start()) + self.external.c.memory.get(e.offset()), 0, 0, obj1);
                    let value_2 = self.Lexer_new(this, value);
                    parser = self.Parser_new(this, value_2, 1);
                    self.Parser_getObj(parser, obj1, 1, Ptr::null(), 0, 0, 0, 0, 0);
                    self.Parser_getObj(parser, obj2, 1, Ptr::null(), 0, 0, 0, 0, 0);
                    self.Parser_getObj(parser, obj3, 1, Ptr::null(), 0, 0, 0, 0, 0);
                    if self.Object_isInt(obj1) == 0 || self.Object_getInt(obj1) != num || self.Object_isInt(obj2) == 0 || self.Object_getInt(obj2) != gen_ || self.Object_isCmd_2(obj3, c!(b"obj")) == 0 {
                        self.Object_free(obj1);
                        self.Object_free(obj2);
                        self.Object_free(obj3);
                        self.Parser_delete(parser);
                        break 'err;
                    }
                    self.Parser_getObj(parser, obj, 0, if self.external.c.memory.get(this.encrypted()) != 0 { this.fileKey() } else { Ptr::null() }, self.external.c.memory.get(this.encAlgorithm()), self.external.c.memory.get(this.keyLength()), num, gen_, recursion);
                    self.Object_free(obj1);
                    self.Object_free(obj2);
                    self.Object_free(obj3);
                    self.Parser_delete(parser);
                }
                2 => {
                    if self.external.c.memory.get(e.offset()) >= self.external.c.memory.get(this.size()) as i64 || self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(self.external.c.memory.get(e.offset())).type_()) as i32 != 1 {
                        self.c_error(1, -1, c!(b"Invalid object stream"), &[]);
                        break 'err;
                    }
                    if self.XRef_getObjectStreamObject(this, self.external.c.memory.get(e.offset()) as i32, self.external.c.memory.get(e.gen_()), num, obj) == 0 {
                        break 'err;
                    }
                }
                _ => {
                    break 'err;
                }
            }
            if self.external.c.memory.get(this.cache().at(15).num()) >= 0 {
                self.Object_free(this.cache().at(15).obj());
            }
            i = 15;
            while i > 0 {
                self.external.c.memory.copy(this.cache().at(i), this.cache().at(i - 1));
                i -= 1;
            }
            self.external.c.memory.set(this.cache().num(), num);
            self.external.c.memory.set(this.cache().gen_(), gen_);
            self.Object_copy(obj, this.cache().obj());
            let result_3 = obj;
            self.external.c.memory.leave(frame);
            return result_3;
        }
        let result_4 = self.Object_initNull(obj);
        self.external.c.memory.leave(frame);
        result_4
    }

    fn XRefCacheEntry_init_3(&mut self, this: Ptr<XRefCacheEntry>) {
        self.Object_init(this.obj());
    }

    fn XRef_getObjectStreamObject(&mut self, this: Ptr<XRef>, objStrNum: i32, objIdx: i32, objNum: i32, obj: Ptr<Object>) -> i32 {
        let mut objStr: Ptr<ObjectStream> = Ptr::null();
        objStr = self.XRef_getObjectStream(this, objStrNum);
        if objStr.is_null() {
            return 0;
        }
        self.XRef_cleanObjectStreamCache(this);
        self.ObjectStream_getObject(objStr, objIdx, objNum, obj);
        1
    }

    pub(crate) fn XRef_getDocInfoNF(&mut self, this: Ptr<XRef>, obj: Ptr<Object>) -> Ptr<Object> {
        self.Object_dictLookupNF(this.trailerDict(), c!(b"Info"), obj)
    }

    pub(crate) fn XRef_okToPrint(&mut self, this: Ptr<XRef>, ignoreOwnerPW: i32) -> i32 {
        i32::from(ignoreOwnerPW == 0 && self.external.c.memory.get(this.ownerPasswordOk()) != 0 || self.external.c.memory.get(this.permFlags()) & 4 != 0)
    }

    fn XRef_getObjectStream(&mut self, this: Ptr<XRef>, objStrNum: i32) -> Ptr<ObjectStream> {
        let mut objStr: Ptr<ObjectStream> = Ptr::null();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if !self.external.c.memory.get(this.objStrs()).is_null() && self.ObjectStream_getObjStrNum(self.external.c.memory.get(this.objStrs())) == objStrNum {
            objStr = self.external.c.memory.get(this.objStrs());
            let old = self.external.c.memory.get(this.objStrTime());
            self.external.c.memory.set(this.objStrTime(), old.wrapping_add(1));
            self.external.c.memory.set(this.objStrLastUse(), old);
            return objStr;
        }
        i = 1;
        while i < self.external.c.memory.get(this.objStrCacheLength()) {
            if !self.external.c.memory.get(this.objStrs().at(i)).is_null() && self.ObjectStream_getObjStrNum(self.external.c.memory.get(this.objStrs().at(i))) == objStrNum {
                objStr = self.external.c.memory.get(this.objStrs().at(i));
                j = i;
                while j > 0 {
                    self.external.c.memory.set(this.objStrs().at(j), self.external.c.memory.get(this.objStrs().at(j - 1)));
                    self.external.c.memory.set(this.objStrLastUse().at(j), self.external.c.memory.get(this.objStrLastUse().at(j - 1)));
                    j -= 1;
                }
                self.external.c.memory.set(this.objStrs(), objStr);
                let old_2 = self.external.c.memory.get(this.objStrTime());
                self.external.c.memory.set(this.objStrTime(), old_2.wrapping_add(1));
                self.external.c.memory.set(this.objStrLastUse(), old_2);
                return objStr;
            }
            i += 1;
        }
        objStr = self.ObjectStream_new(this, objStrNum);
        if self.ObjectStream_isOk(objStr) == 0 {
            self.ObjectStream_delete(objStr);
            return Ptr::null();
        }
        if self.external.c.memory.get(this.objStrCacheLength()) == 128 {
            self.ObjectStream_delete(self.external.c.memory.get(this.objStrs().at(127)));
            self.external.c.memory.set(this.objStrCacheLength(), self.external.c.memory.get(this.objStrCacheLength()) - 1);
        }
        j = self.external.c.memory.get(this.objStrCacheLength());
        while j > 0 {
            self.external.c.memory.set(this.objStrs().at(j), self.external.c.memory.get(this.objStrs().at(j - 1)));
            self.external.c.memory.set(this.objStrLastUse().at(j), self.external.c.memory.get(this.objStrLastUse().at(j - 1)));
            j -= 1;
        }
        self.external.c.memory.set(this.objStrCacheLength(), self.external.c.memory.get(this.objStrCacheLength()) + 1);
        self.external.c.memory.set(this.objStrs(), objStr);
        let old_3 = self.external.c.memory.get(this.objStrTime());
        self.external.c.memory.set(this.objStrTime(), old_3.wrapping_add(1));
        self.external.c.memory.set(this.objStrLastUse(), old_3);
        objStr
    }

    fn XRef_cleanObjectStreamCache(&mut self, this: Ptr<XRef>) {
        if self.external.c.memory.get(this.objStrCacheLength()) > 1 && self.external.c.memory.get(this.objStrTime()).wrapping_sub(self.external.c.memory.get(this.objStrLastUse().at(self.external.c.memory.get(this.objStrCacheLength()) - 1))) > 1000 {
            self.ObjectStream_delete(self.external.c.memory.get(this.objStrs().at(self.external.c.memory.get(this.objStrCacheLength()) - 1)));
            self.external.c.memory.set(this.objStrs().at(self.external.c.memory.get(this.objStrCacheLength()) - 1), Ptr::null());
            self.external.c.memory.set(this.objStrCacheLength(), self.external.c.memory.get(this.objStrCacheLength()) - 1);
        }
    }

    fn ObjectStream_getObject(&mut self, this: Ptr<ObjectStream>, objIdx: i32, objNum: i32, obj: Ptr<Object>) -> Ptr<Object> {
        if objIdx < 0 || objIdx >= self.external.c.memory.get(this.nObjects()) || objNum != self.external.c.memory.get(self.external.c.memory.get(this.objNums()).at(objIdx)) {
            self.Object_initNull(obj);
        } else {
            self.Object_copy(self.external.c.memory.get(this.objs()).at(objIdx), obj);
        }
        obj
    }

    pub(crate) fn XRef_getStreamEnd(&mut self, this: Ptr<XRef>, streamStart: i64, streamEnd: Ptr<i64>) -> i32 {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut m: i32 = 0;
        if self.external.c.memory.get(this.streamEndsLen()) == 0 || streamStart > self.external.c.memory.get(self.external.c.memory.get(this.streamEnds()).at(self.external.c.memory.get(this.streamEndsLen()) - 1)) {
            return 0;
        }
        a = -1;
        b = self.external.c.memory.get(this.streamEndsLen()) - 1;
        while b - a > 1 {
            m = (a + b) / 2;
            if streamStart <= self.external.c.memory.get(self.external.c.memory.get(this.streamEnds()).at(m)) {
                b = m;
            } else {
                a = m;
            }
        }
        self.external.c.memory.set(streamEnd, self.external.c.memory.get(self.external.c.memory.get(this.streamEnds()).at(b)));
        1
    }

    fn ObjectStream_getObjStrNum(&mut self, this: Ptr<ObjectStream>) -> i32 {
        self.external.c.memory.get(this.objStrNum())
    }

    fn ObjectStream_new(&mut self, xref: Ptr<XRef>, objStrNumA: i32) -> Ptr<ObjectStream> {
        let made: Ptr<ObjectStream> = self.external.c.memory.malloc(32).cast::<ObjectStream>();
        self.ObjectStream_init(made, xref, objStrNumA);
        made
    }

    fn ObjectStream_isOk(&mut self, this: Ptr<ObjectStream>) -> i32 {
        self.external.c.memory.get(this.ok())
    }

    fn ObjectStream_delete(&mut self, object: Ptr<ObjectStream>) {
        if !object.is_null() {
            self.ObjectStream_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn XRef_drop(&mut self, this: Ptr<XRef>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 16 {
            if self.external.c.memory.get(this.cache().at(i).num()) >= 0 {
                self.Object_free(this.cache().at(i).obj());
            }
            i += 1;
        }
        self.gfree(self.external.c.memory.get(this.entries()).cast::<Void>());
        self.Object_free(this.trailerDict());
        if !self.external.c.memory.get(this.xrefTablePos()).is_null() {
            self.gfree(self.external.c.memory.get(this.xrefTablePos()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.streamEnds()).is_null() {
            self.gfree(self.external.c.memory.get(this.streamEnds()).cast::<Void>());
        }
        i = 0;
        while i < 128 {
            if !self.external.c.memory.get(this.objStrs().at(i)).is_null() {
                self.ObjectStream_delete(self.external.c.memory.get(this.objStrs().at(i)));
            }
            i += 1;
        }
    }

    fn ObjectStream_init(&mut self, this: Ptr<ObjectStream>, xref: Ptr<XRef>, objStrNumA: i32) {
        let frame = self.external.c.memory.enter();
        let objStr = self.external.c.memory.local::<Object>(1);
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let mut str: Ptr<Stream> = Ptr::null();
        let mut lexer: Ptr<Lexer> = Ptr::null();
        let mut parser: Ptr<Parser> = Ptr::null();
        let mut offsets: Ptr<i32> = Ptr::null();
        let mut first: i32 = 0;
        let mut i: i32 = 0;
        self.Object_init(objStr);
        self.Object_init(obj1);
        self.Object_init(obj2);
        self.external.c.memory.set(this.objStrNum(), objStrNumA);
        self.external.c.memory.set(this.nObjects(), 0);
        self.external.c.memory.set(this.objs(), Ptr::null());
        self.external.c.memory.set(this.objNums(), Ptr::null());
        self.external.c.memory.set(this.ok(), 0);
        'err1: {
            let value = self.XRef_fetch(xref, self.external.c.memory.get(this.objStrNum()), 0, objStr, 0);
            if self.Object_isStream(value) == 0 {
                break 'err1;
            }
            let value_2 = self.Object_streamGetDict(objStr);
            let value_3 = self.Dict_lookup(value_2, c!(b"N"), obj1, 0);
            if self.Object_isInt(value_3) == 0 {
                self.Object_free(obj1);
                break 'err1;
            }
            let value_4 = self.Object_getInt(obj1);
            self.external.c.memory.set(this.nObjects(), value_4);
            self.Object_free(obj1);
            if self.external.c.memory.get(this.nObjects()) <= 0 {
                break 'err1;
            }
            let value_5 = self.Object_streamGetDict(objStr);
            let value_6 = self.Dict_lookup(value_5, c!(b"First"), obj1, 0);
            if self.Object_isInt(value_6) == 0 {
                self.Object_free(obj1);
                break 'err1;
            }
            first = self.Object_getInt(obj1);
            self.Object_free(obj1);
            if first < 0 {
                break 'err1;
            }
            if self.external.c.memory.get(this.nObjects()) > 1000000 {
                self.c_error(1, -1, c!(b"Too many objects in an object stream"), &[]);
                break 'err1;
            }
            let value_7 = self.Object_newArray(self.external.c.memory.get(this.nObjects()));
            self.external.c.memory.set(this.objs(), value_7);
            let value_8 = self.gmallocn(self.external.c.memory.get(this.nObjects()), 4).cast::<i32>();
            self.external.c.memory.set(this.objNums(), value_8);
            offsets = self.gmallocn(self.external.c.memory.get(this.nObjects()), 4).cast::<i32>();
            self.Object_streamReset(objStr);
            self.Object_initNull(obj1);
            let value_9 = self.Object_getStream(objStr);
            str = self.EmbedStream_new(value_9, obj1, 1, first as i64).cast::<Stream>();
            lexer = self.Lexer_new(xref, str);
            parser = self.Parser_new(xref, lexer, 0);
            'err2: {
                i = 0;
                while i < self.external.c.memory.get(this.nObjects()) {
                    self.Parser_getObj(parser, obj1, 1, Ptr::null(), 0, 0, 0, 0, 0);
                    self.Parser_getObj(parser, obj2, 1, Ptr::null(), 0, 0, 0, 0, 0);
                    if self.Object_isInt(obj1) == 0 || self.Object_isInt(obj2) == 0 {
                        self.Object_free(obj1);
                        self.Object_free(obj2);
                        self.Parser_delete(parser);
                        self.gfree(offsets.cast::<Void>());
                        break 'err2;
                    }
                    let value_10 = self.Object_getInt(obj1);
                    self.external.c.memory.set(self.external.c.memory.get(this.objNums()).at(i), value_10);
                    let value_11 = self.Object_getInt(obj2);
                    self.external.c.memory.set(offsets.at(i), value_11);
                    self.Object_free(obj1);
                    self.Object_free(obj2);
                    if self.external.c.memory.get(self.external.c.memory.get(this.objNums()).at(i)) < 0 || self.external.c.memory.get(offsets.at(i)) < 0 || i > 0 && self.external.c.memory.get(offsets.at(i)) < self.external.c.memory.get(offsets.at(i - 1)) {
                        self.Parser_delete(parser);
                        self.gfree(offsets.cast::<Void>());
                        break 'err2;
                    }
                    i += 1;
                }
                self.Lexer_skipToEOF(lexer);
                self.Parser_delete(parser);
                if first < self.external.c.memory.get(offsets) {
                    let value_12 = self.Object_getStream(objStr);
                    self.Stream_discardChars_virtual(value_12, (self.external.c.memory.get(offsets) - first) as u32);
                }
                i = 0;
                while i < self.external.c.memory.get(this.nObjects()) {
                    self.Object_initNull(obj1);
                    if i == self.external.c.memory.get(this.nObjects()) - 1 {
                        let value_13 = self.Object_getStream(objStr);
                        str = self.EmbedStream_new(value_13, obj1, 0, 0).cast::<Stream>();
                    } else {
                        let value_14 = self.Object_getStream(objStr);
                        str = self.EmbedStream_new(value_14, obj1, 1, (self.external.c.memory.get(offsets.at(i + 1)) - self.external.c.memory.get(offsets.at(i))) as i64).cast::<Stream>();
                    }
                    lexer = self.Lexer_new(xref, str);
                    parser = self.Parser_new(xref, lexer, 0);
                    self.Parser_getObj(parser, self.external.c.memory.get(this.objs()).at(i), 0, Ptr::null(), 0, 0, 0, 0, 0);
                    self.Lexer_skipToEOF(lexer);
                    self.Parser_delete(parser);
                    i += 1;
                }
                self.gfree(offsets.cast::<Void>());
                self.external.c.memory.set(this.ok(), 1);
            }
            self.Object_streamClose(objStr);
        }
        self.Object_free(objStr);
        self.external.c.memory.leave(frame);
    }

    fn ObjectStream_drop(&mut self, this: Ptr<ObjectStream>) {
        let mut i: i32 = 0;
        if !self.external.c.memory.get(this.objs()).is_null() {
            i = 0;
            while i < self.external.c.memory.get(this.nObjects()) {
                self.Object_free(self.external.c.memory.get(this.objs()).at(i));
                i += 1;
            }
            self.external.c.memory.free(self.external.c.memory.get(this.objs()).cast::<Void>());
        }
        self.gfree(self.external.c.memory.get(this.objNums()).cast::<Void>());
    }

    pub(crate) fn XRef_new(&mut self, strA: Ptr<BaseStream>, repair: i32) -> Ptr<XRef> {
        let made: Ptr<XRef> = self.external.c.memory.malloc(2104).cast::<XRef>();
        self.XRef_init(made, strA, repair);
        made
    }

    fn Object_newArray(&mut self, count: i32) -> Ptr<Object> {
        let list: Ptr<Object> = self.external.c.memory.malloc((count as u64).wrapping_mul(16)).cast::<Object>();
        let mut i: i32 = 0;
        while i < count {
            self.Object_init(list.at(i));
            i += 1;
        }
        list
    }

    fn XRef_init(&mut self, this: Ptr<XRef>, strA: Ptr<BaseStream>, repair: i32) {
        let frame = self.external.c.memory.enter();
        let pos = self.external.c.memory.local::<i64>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        self.Object_init(this.trailerDict());
        let mut i: i32 = 0;
        while i < 16 {
            self.XRefCacheEntry_init_3(this.cache().at(i));
            i += 1;
        }
        self.Object_init(obj);
        let mut posSet: Ptr<XRefPosSet> = Ptr::null();
        let mut i: i32 = 0;
        self.external.c.memory.set(this.ok(), 1);
        self.external.c.memory.set(this.errCode(), 0);
        self.external.c.memory.set(this.repaired(), 0);
        self.external.c.memory.set(this.size(), 0);
        self.external.c.memory.set(this.last(), -1);
        self.external.c.memory.set(this.entries(), Ptr::null());
        self.external.c.memory.set(this.lastStartxrefPos(), 0);
        self.external.c.memory.set(this.xrefTablePos(), Ptr::null());
        self.external.c.memory.set(this.xrefTablePosLen(), 0);
        self.external.c.memory.set(this.streamEnds(), Ptr::null());
        self.external.c.memory.set(this.streamEndsLen(), 0);
        i = 0;
        while i < 128 {
            self.external.c.memory.set(this.objStrs().at(i), Ptr::null());
            self.external.c.memory.set(this.objStrLastUse().at(i), 0);
            i += 1;
        }
        self.external.c.memory.set(this.objStrCacheLength(), 0);
        self.external.c.memory.set(this.objStrTime(), 0);
        self.external.c.memory.set(this.encrypted(), 0);
        self.external.c.memory.set(this.permFlags(), 65532);
        self.external.c.memory.set(this.ownerPasswordOk(), 0);
        i = 0;
        while i < 16 {
            self.external.c.memory.set(this.cache().at(i).num(), -1);
            i += 1;
        }
        self.external.c.memory.set(this.str(), strA);
        let value = self.BaseStream_getStart_virtual(self.external.c.memory.get(this.str()));
        self.external.c.memory.set(this.start(), value);
        if repair != 0 {
            let value_2 = self.XRef_constructXRef(this);
            self.external.c.memory.set(this.ok(), value_2);
            if value_2 == 0 {
                self.external.c.memory.set(this.errCode(), 3);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(this.repaired(), 1);
        } else {
            let value_3 = self.XRef_getStartXref(this);
            self.external.c.memory.set(pos, value_3);
            if self.external.c.memory.get(pos) == 0 {
                self.external.c.memory.set(this.errCode(), 3);
                self.external.c.memory.set(this.ok(), 0);
                self.external.c.memory.leave(frame);
                return;
            }
            posSet = self.XRefPosSet_new();
            while self.XRef_readXRef(this, pos, posSet, 0) != 0 {

            }
            let value_4 = self.XRefPosSet_getLength(posSet);
            self.external.c.memory.set(this.xrefTablePosLen(), value_4);
            let value_5 = self.gmallocn(self.external.c.memory.get(this.xrefTablePosLen()), 8).cast::<i64>();
            self.external.c.memory.set(this.xrefTablePos(), value_5);
            i = 0;
            while i < self.external.c.memory.get(this.xrefTablePosLen()) {
                let value_6 = self.XRefPosSet_get(posSet, i);
                self.external.c.memory.set(self.external.c.memory.get(this.xrefTablePos()).at(i), value_6);
                i += 1;
            }
            self.XRefPosSet_delete(posSet);
            if self.external.c.memory.get(this.ok()) == 0 {
                self.external.c.memory.set(this.errCode(), 3);
                self.external.c.memory.leave(frame);
                return;
            }
        }
        self.Object_dictLookupNF(this.trailerDict(), c!(b"Root"), obj);
        if self.Object_isRef(obj) != 0 {
            let value_7 = self.Object_getRefNum(obj);
            self.external.c.memory.set(this.rootNum(), value_7);
            let value_8 = self.Object_getRefGen(obj);
            self.external.c.memory.set(this.rootGen(), value_8);
            self.Object_free(obj);
        } else {
            self.Object_free(obj);
            let value_9 = self.XRef_constructXRef(this);
            self.external.c.memory.set(this.ok(), value_9);
            if value_9 == 0 {
                self.external.c.memory.set(this.errCode(), 3);
                self.external.c.memory.leave(frame);
                return;
            }
        }
        let value_10 = self.Object_getDict(this.trailerDict());
        self.Dict_setXRef(value_10, this);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn XRef_setEncryption(&mut self, this: Ptr<XRef>, permFlagsA: i32, ownerPasswordOkA: i32, fileKeyA: Ptr<u8>, keyLengthA: i32, encVersionA: i32, encAlgorithmA: u32) {
        let mut i: i32 = 0;
        self.external.c.memory.set(this.encrypted(), 1);
        self.external.c.memory.set(this.permFlags(), permFlagsA);
        self.external.c.memory.set(this.ownerPasswordOk(), ownerPasswordOkA);
        if keyLengthA <= 32 {
            self.external.c.memory.set(this.keyLength(), keyLengthA);
        } else {
            self.external.c.memory.set(this.keyLength(), 32);
        }
        i = 0;
        while i < self.external.c.memory.get(this.keyLength()) {
            self.external.c.memory.set(this.fileKey().at(i), self.external.c.memory.get(fileKeyA.at(i)));
            i += 1;
        }
        self.external.c.memory.set(this.encVersion(), encVersionA);
        self.external.c.memory.set(this.encAlgorithm(), encAlgorithmA);
    }

    fn XRef_constructXRef(&mut self, this: Ptr<XRef>) -> i32 {
        let frame = self.external.c.memory.enter();
        let lastObjNum = self.external.c.memory.local::<i32>(1);
        let buf = self.external.c.memory.local::<i8>(4097);
        let obj = self.external.c.memory.local::<Object>(1);
        let type_ = self.external.c.memory.local::<Object>(1);
        let mut streamObjNums: Ptr<i32> = Ptr::null();
        let mut streamObjNumsLen: i32 = 0;
        let mut streamObjNumsSize: i32 = 0;
        self.external.c.memory.set(lastObjNum, -1);
        self.external.c.memory.set(this.rootNum(), -1);
        let mut streamEndsSize: i32 = 0;
        self.external.c.memory.set(this.streamEndsLen(), 0);
        self.Stream_reset_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
        let mut bufPos: i64 = self.external.c.memory.get(this.start());
        let mut p: Ptr<i8> = buf;
        let mut end: Ptr<i8> = buf;
        let mut startOfLine: i32 = 1;
        let mut eof: i32 = 0;
        while true {
            if end.since(p) < 256 && eof == 0 {
                self.external.c.memory.memcpy(buf.cast::<Void>(), p.cast::<Void>(), end.since(p) as u64);
                bufPos += p.since(buf);
                p = buf.at(end.since(p));
                let n: i32 = buf.at(4096).since(p) as i32;
                let m: i32 = self.Stream_getBlock_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), p, n);
                end = p.at(m);
                self.external.c.memory.set(end, b'\0' as i8);
                p = buf;
                eof = i32::from(m < n);
            }
            if p == end && eof != 0 {
                break;
            }
            if startOfLine != 0 && self.external.c.memory.strncmp(p, c!(b"trailer"), 7) == 0 {
                self.XRef_constructTrailerDict(this, bufPos + p.at(7).since(buf));
                p = p.at(7);
                startOfLine = 0;
            } else if startOfLine != 0 && self.external.c.memory.strncmp(p, c!(b"endstream"), 9) == 0 {
                if self.external.c.memory.get(this.streamEndsLen()) == streamEndsSize {
                    streamEndsSize += 64;
                    let value = self.greallocn(self.external.c.memory.get(this.streamEnds()).cast::<Void>(), streamEndsSize, 8).cast::<i64>();
                    self.external.c.memory.set(this.streamEnds(), value);
                }
                let old = self.external.c.memory.get(this.streamEndsLen());
                self.external.c.memory.set(this.streamEndsLen(), old + 1);
                self.external.c.memory.set(self.external.c.memory.get(this.streamEnds()).at(old), bufPos + p.since(buf));
                p = p.at(9);
                startOfLine = 0;
            } else if startOfLine != 0 && self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32 {
                p = self.XRef_constructObjectEntry(this, p, bufPos + p.since(buf), lastObjNum);
                startOfLine = 0;
            } else if self.external.c.memory.get(p) as i32 == b'>' as i32 && self.external.c.memory.get(p.at(1)) as i32 == b'>' as i32 {
                p = p.at(2);
                startOfLine = 0;
                while self.external.c.memory.get(p) as i32 == b'\t' as i32 || self.external.c.memory.get(p) as i32 == b'\n' as i32 || self.external.c.memory.get(p) as i32 == b'\x0c' as i32 || self.external.c.memory.get(p) as i32 == b'\r' as i32 || self.external.c.memory.get(p) as i32 == b' ' as i32 {
                    if self.external.c.memory.get(p) as i32 == b'\n' as i32 || self.external.c.memory.get(p) as i32 == b'\r' as i32 {
                        startOfLine = 1;
                    }
                    p = p.at(1);
                }
                if self.external.c.memory.strncmp(p, c!(b"stream"), 6) == 0 {
                    if self.external.c.memory.get(lastObjNum) >= 0 {
                        if streamObjNumsLen == streamObjNumsSize {
                            streamObjNumsSize += 64;
                            streamObjNums = self.greallocn(streamObjNums.cast::<Void>(), streamObjNumsSize, 4).cast::<i32>();
                        }
                        let old_2 = streamObjNumsLen;
                        streamObjNumsLen += 1;
                        self.external.c.memory.set(streamObjNums.at(old_2), self.external.c.memory.get(lastObjNum));
                    }
                    p = p.at(6);
                    startOfLine = 0;
                }
            } else {
                if self.external.c.memory.get(p) as i32 == b'\n' as i32 || self.external.c.memory.get(p) as i32 == b'\r' as i32 {
                    startOfLine = 1;
                } else if self.Lexer_isSpace(self.external.c.memory.get(p) as i32 & 255) == 0 {
                    startOfLine = 0;
                }
                p = p.at(1);
            }
        }
        let mut i: i32 = 0;
        while i < streamObjNumsLen {
            self.Object_init(obj);
            self.XRef_fetch(this, self.external.c.memory.get(streamObjNums.at(i)), self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(self.external.c.memory.get(streamObjNums.at(i))).gen_()), obj, 0);
            if self.Object_isStream(obj) != 0 {
                let dict: Ptr<Dict> = self.Object_streamGetDict(obj);
                self.Object_init(type_);
                self.Dict_lookup(dict, c!(b"Type"), type_, 0);
                if self.Object_isName_2(type_, c!(b"XRef")) != 0 {
                    self.XRef_saveTrailerDict(this, dict, 1);
                } else if self.Object_isName_2(type_, c!(b"ObjStm")) != 0 {
                    self.XRef_constructObjectStreamEntries(this, obj, self.external.c.memory.get(streamObjNums.at(i)));
                }
                self.Object_free(type_);
            }
            self.Object_free(obj);
            i += 1;
        }
        self.gfree(streamObjNums.cast::<Void>());
        let mut i: i32 = 0;
        while i < 16 {
            if self.external.c.memory.get(this.cache().at(i).num()) >= 0 {
                self.Object_free(this.cache().at(i).obj());
                self.external.c.memory.set(this.cache().at(i).num(), -1);
            }
            i += 1;
        }
        if self.external.c.memory.get(this.rootNum()) < 0 {
            self.c_error(1, -1, c!(b"Couldn't find trailer dictionary"), &[]);
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.leave(frame);
        1
    }

    fn XRef_getStartXref(&mut self, this: Ptr<XRef>) -> i64 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(1025);
        let mut p: Ptr<i8> = Ptr::null();
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        self.Stream_setPos_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), 1024, -1);
        n = self.Stream_getBlock_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), buf, 1024);
        self.external.c.memory.set(buf.at(n), b'\0' as i8);
        i = n - 9;
        'repeat: while i >= 0 {
            if self.external.c.memory.strncmp(buf.at(i), c!(b"startxref"), 9) == 0 {
                break 'repeat;
            }
            i -= 1;
        }
        if i < 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        p = buf.at(i + 9);
        while self.external.c.memory.isspace(self.external.c.memory.get(p) as i32 & 255) != 0 {
            p = p.at(1);
        }
        let value = self.XRef_strToFileOffset(this, p);
        self.external.c.memory.set(this.lastXRefPos(), value);
        let value_2 = self.Stream_getPos_virtual(self.external.c.memory.get(this.str()).cast::<Stream>()) - n as i64 + i as i64;
        self.external.c.memory.set(this.lastStartxrefPos(), value_2);
        let result = self.external.c.memory.get(this.lastXRefPos());
        self.external.c.memory.leave(frame);
        result
    }

    fn XRefPosSet_new(&mut self) -> Ptr<XRefPosSet> {
        let made: Ptr<XRefPosSet> = self.external.c.memory.malloc(16).cast::<XRefPosSet>();
        self.XRefPosSet_init(made);
        made
    }

    fn XRef_readXRef(&mut self, this: Ptr<XRef>, pos: Ptr<i64>, posSet: Ptr<XRefPosSet>, hybrid: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let obj = self.external.c.memory.local::<Object>(1);
        let buf = self.external.c.memory.local::<i8>(100);
        let mut parser: Ptr<Parser> = Ptr::null();
        let mut more: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        self.Object_init(obj);
        if self.XRefPosSet_check(posSet, self.external.c.memory.get(pos)) != 0 {
            self.c_error(0, -1, c!(b"Infinite loop in xref table"), &[]);
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.XRefPosSet_add(posSet, self.external.c.memory.get(pos));
        self.Stream_setPos_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), self.external.c.memory.get(this.start()) + self.external.c.memory.get(pos), 0);
        n = self.Stream_getBlock_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), buf, 100);
        i = 0;
        while i < n && self.Lexer_isSpace(self.external.c.memory.get(buf.at(i)) as i32) != 0 {
            i += 1;
        }
        'err: {
            if hybrid == 0 && i + 4 < n && self.external.c.memory.get(buf.at(i)) as i32 == b'x' as i32 && self.external.c.memory.get(buf.at(i + 1)) as i32 == b'r' as i32 && self.external.c.memory.get(buf.at(i + 2)) as i32 == b'e' as i32 && self.external.c.memory.get(buf.at(i + 3)) as i32 == b'f' as i32 && self.Lexer_isSpace(self.external.c.memory.get(buf.at(i + 4)) as i32) != 0 {
                more = self.XRef_readXRefTable(this, pos, i + 5, posSet);
            } else {
                self.Object_initNull(obj);
                let value = self.BaseStream_makeSubStream_virtual(self.external.c.memory.get(this.str()), self.external.c.memory.get(this.start()) + self.external.c.memory.get(pos), 0, 0, obj);
                let value_2 = self.Lexer_new(Ptr::null(), value);
                parser = self.Parser_new(Ptr::null(), value_2, 1);
                let value_3 = self.Parser_getObj(parser, obj, 1, Ptr::null(), 0, 0, 0, 0, 0);
                if self.Object_isInt(value_3) == 0 {
                    break 'err;
                }
                self.Object_free(obj);
                let value_4 = self.Parser_getObj(parser, obj, 1, Ptr::null(), 0, 0, 0, 0, 0);
                if self.Object_isInt(value_4) == 0 {
                    break 'err;
                }
                self.Object_free(obj);
                let value_5 = self.Parser_getObj(parser, obj, 1, Ptr::null(), 0, 0, 0, 0, 0);
                if self.Object_isCmd_2(value_5, c!(b"obj")) == 0 {
                    break 'err;
                }
                self.Object_free(obj);
                let value_6 = self.Parser_getObj(parser, obj, 0, Ptr::null(), 0, 0, 0, 0, 0);
                if self.Object_isStream(value_6) == 0 {
                    break 'err;
                }
                let value_7 = self.Object_getStream(obj);
                more = self.XRef_readXRefStream(this, value_7, pos, hybrid);
                self.Object_free(obj);
                self.Parser_delete(parser);
            }
            let result = more;
            self.external.c.memory.leave(frame);
            return result;
        }
        self.Object_free(obj);
        self.Parser_delete(parser);
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.leave(frame);
        0
    }

    fn XRefPosSet_getLength(&mut self, this: Ptr<XRefPosSet>) -> i32 {
        self.external.c.memory.get(this.len())
    }

    fn XRefPosSet_get(&mut self, this: Ptr<XRefPosSet>, idx: i32) -> i64 {
        self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(idx))
    }

    fn XRefPosSet_delete(&mut self, object: Ptr<XRefPosSet>) {
        if !object.is_null() {
            self.XRefPosSet_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn XRef_constructTrailerDict(&mut self, this: Ptr<XRef>, pos: i64) {
        let frame = self.external.c.memory.enter();
        let newTrailerDict = self.external.c.memory.local::<Object>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        self.Object_init(newTrailerDict);
        self.Object_init(obj);
        self.Object_initNull(obj);
        let value = self.BaseStream_makeSubStream_virtual(self.external.c.memory.get(this.str()), pos, 0, 0, obj);
        let value_2 = self.Lexer_new(Ptr::null(), value);
        let parser: Ptr<Parser> = self.Parser_new(Ptr::null(), value_2, 0);
        self.Parser_getObj(parser, newTrailerDict, 0, Ptr::null(), 0, 0, 0, 0, 0);
        if self.Object_isDict(newTrailerDict) != 0 {
            let value_3 = self.Object_getDict(newTrailerDict);
            self.XRef_saveTrailerDict(this, value_3, 0);
        }
        self.Object_free(newTrailerDict);
        self.Parser_delete(parser);
        self.external.c.memory.leave(frame);
    }

    fn XRef_constructObjectEntry(&mut self, this: Ptr<XRef>, mut p: Ptr<i8>, pos: i64, objNum: Ptr<i32>) -> Ptr<i8> {
        let mut num: i32 = 0;
        loop {
            num = num * 10 + (self.external.c.memory.get(p) as i32 - b'0' as i32);
            p = p.at(1);
            if !(self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32 && num < 100000000) {
                break;
            }
        }
        if self.external.c.memory.get(p) as i32 != b'\t' as i32 && self.external.c.memory.get(p) as i32 != b'\x0c' as i32 && self.external.c.memory.get(p) as i32 != b' ' as i32 {
            return p;
        }
        loop {
            p = p.at(1);
            if !(self.external.c.memory.get(p) as i32 == b'\t' as i32 || self.external.c.memory.get(p) as i32 == b'\x0c' as i32 || self.external.c.memory.get(p) as i32 == b' ' as i32) {
                break;
            }
        }
        if !(self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32) {
            return p;
        }
        let mut gen_: i32 = 0;
        loop {
            gen_ = gen_ * 10 + (self.external.c.memory.get(p) as i32 - b'0' as i32);
            p = p.at(1);
            if !(self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32 && gen_ < 100000000) {
                break;
            }
        }
        if self.external.c.memory.get(p) as i32 != b'\t' as i32 && self.external.c.memory.get(p) as i32 != b'\x0c' as i32 && self.external.c.memory.get(p) as i32 != b' ' as i32 {
            return p;
        }
        loop {
            p = p.at(1);
            if !(self.external.c.memory.get(p) as i32 == b'\t' as i32 || self.external.c.memory.get(p) as i32 == b'\x0c' as i32 || self.external.c.memory.get(p) as i32 == b' ' as i32) {
                break;
            }
        }
        if self.external.c.memory.strncmp(p, c!(b"obj"), 3) != 0 {
            return p;
        }
        if self.XRef_constructXRefEntry(this, num, gen_, pos - self.external.c.memory.get(this.start()), 1) != 0 {
            self.external.c.memory.set(objNum, num);
        }
        p
    }

    fn XRef_saveTrailerDict(&mut self, this: Ptr<XRef>, dict: Ptr<Dict>, isXRefStream: i32) {
        let frame = self.external.c.memory.enter();
        let obj = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj);
        self.Dict_lookupNF(dict, c!(b"Root"), obj);
        if self.Object_isRef(obj) != 0 {
            let newRootNum: i32 = self.Object_getRefNum(obj);
            if isXRefStream == 0 || newRootNum <= self.external.c.memory.get(this.last()) {
                self.external.c.memory.set(this.rootNum(), newRootNum);
                let value = self.Object_getRefGen(obj);
                self.external.c.memory.set(this.rootGen(), value);
                if self.Object_isNone(this.trailerDict()) == 0 {
                    self.Object_free(this.trailerDict());
                }
                self.Object_initDict_2(this.trailerDict(), dict);
            }
        }
        self.Object_free(obj);
        self.external.c.memory.leave(frame);
    }

    fn XRef_constructObjectStreamEntries(&mut self, this: Ptr<XRef>, objStr: Ptr<Object>, objStrObjNum: i32) {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj1);
        self.Object_init(obj2);
        let value = self.Object_streamGetDict(objStr);
        let value_2 = self.Dict_lookup(value, c!(b"N"), obj1, 0);
        if self.Object_isInt(value_2) == 0 {
            self.Object_free(obj1);
            self.external.c.memory.leave(frame);
            return;
        }
        let nObjects: i32 = self.Object_getInt(obj1);
        self.Object_free(obj1);
        if nObjects <= 0 || nObjects > 1000000 {
            self.external.c.memory.leave(frame);
            return;
        }
        let value_3 = self.Object_getStream(objStr);
        let value_4 = self.Stream_copy_virtual(value_3);
        let value_5 = self.Lexer_new(Ptr::null(), value_4);
        let parser: Ptr<Parser> = self.Parser_new(Ptr::null(), value_5, 0);
        let mut i: i32 = 0;
        while i < nObjects {
            self.Parser_getObj(parser, obj1, 1, Ptr::null(), 0, 0, 0, 0, 0);
            self.Parser_getObj(parser, obj2, 1, Ptr::null(), 0, 0, 0, 0, 0);
            if self.Object_isInt(obj1) != 0 && self.Object_isInt(obj2) != 0 {
                let num: i32 = self.Object_getInt(obj1);
                if num >= 0 && num < 1000000 {
                    self.XRef_constructXRefEntry(this, num, i, objStrObjNum as i64, 2);
                }
            }
            self.Object_free(obj2);
            self.Object_free(obj1);
            i += 1;
        }
        self.Parser_delete(parser);
        self.external.c.memory.leave(frame);
    }

    fn XRef_strToFileOffset(&mut self, this: Ptr<XRef>, s: Ptr<i8>) -> i64 {
        let mut x: i64 = 0;
        let mut d: i64 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        x = 0;
        p = s;
        'repeat: while self.external.c.memory.get(p) != 0 && self.external.c.memory.isdigit(self.external.c.memory.get(p) as i32 & 255) != 0 {
            d = (self.external.c.memory.get(p) as i32 - b'0' as i32) as i64;
            if x > (9223372036854775807 - d) / 10 {
                break 'repeat;
            }
            x = 10 * x + d;
            p = p.at(1);
        }
        x
    }

    fn XRefPosSet_init(&mut self, this: Ptr<XRefPosSet>) {
        self.external.c.memory.set(this.size(), 16);
        self.external.c.memory.set(this.len(), 0);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 8).cast::<i64>();
        self.external.c.memory.set(this.tab(), value);
    }

    fn XRefPosSet_check(&mut self, this: Ptr<XRefPosSet>, pos: i64) -> i32 {
        let mut i: i32 = 0;
        i = self.XRefPosSet_find(this, pos);
        i32::from(i < self.external.c.memory.get(this.len()) && self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(i)) == pos)
    }

    fn XRefPosSet_add(&mut self, this: Ptr<XRefPosSet>, pos: i64) {
        let mut i: i32 = 0;
        i = self.XRefPosSet_find(this, pos);
        if i < self.external.c.memory.get(this.len()) && self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(i)) == pos {
            return;
        }
        if self.external.c.memory.get(this.len()) == self.external.c.memory.get(this.size()) {
            if self.external.c.memory.get(this.size()) > 1073741823 {
                self.gMemError(c!(b"Integer overflow in XRefPosSet::add()"));
            }
            self.external.c.memory.set(this.size(), self.external.c.memory.get(this.size()) * 2);
            let value = self.greallocn(self.external.c.memory.get(this.tab()).cast::<Void>(), self.external.c.memory.get(this.size()), 8).cast::<i64>();
            self.external.c.memory.set(this.tab(), value);
        }
        if i < self.external.c.memory.get(this.len()) {
            self.external.c.memory.memmove(self.external.c.memory.get(this.tab()).at(i + 1).cast::<Void>(), self.external.c.memory.get(this.tab()).at(i).cast::<Void>(), ((self.external.c.memory.get(this.len()) - i) as u64).wrapping_mul(8));
        }
        self.external.c.memory.set(self.external.c.memory.get(this.tab()).at(i), pos);
        self.external.c.memory.set(this.len(), self.external.c.memory.get(this.len()) + 1);
    }

    fn XRef_readXRefTable(&mut self, this: Ptr<XRef>, pos: Ptr<i64>, offset: i32, posSet: Ptr<XRefPosSet>) -> i32 {
        let frame = self.external.c.memory.enter();
        let entry = self.external.c.memory.local::<XRefEntry>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let buf = self.external.c.memory.local::<i8>(6);
        let pos2 = self.external.c.memory.local::<i64>(1);
        let mut parser: Ptr<Parser> = Ptr::null();
        let mut off: i64 = 0;
        let mut more: i32 = 0;
        let mut first: i32 = 0;
        let mut n: i32 = 0;
        let mut digit: i32 = 0;
        let mut newSize: i32 = 0;
        let mut gen_: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        self.Object_init(obj);
        self.Object_init(obj2);
        self.Stream_setPos_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), self.external.c.memory.get(this.start()) + self.external.c.memory.get(pos) + offset as i64, 0);
        'err1: {
            while true {
                loop {
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                    if self.Lexer_isSpace(c) == 0 {
                        break;
                    }
                }
                if c == b't' as i32 {
                    if self.Stream_getBlock_virtual(self.external.c.memory.get(this.str()).cast::<Stream>(), buf, 6) != 6 || self.external.c.memory.memcmp(buf.cast::<Void>(), c!(b"railer").cast::<Void>(), 6) != 0 {
                        break 'err1;
                    }
                    break;
                }
                if c < b'0' as i32 || c > b'9' as i32 {
                    break 'err1;
                }
                first = 0;
                loop {
                    digit = c - b'0' as i32;
                    if first > (2147483647 - digit) / 10 {
                        break 'err1;
                    }
                    first = first * 10 + digit;
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                    if !(c >= b'0' as i32 && c <= b'9' as i32) {
                        break;
                    }
                }
                if self.Lexer_isSpace(c) == 0 {
                    break 'err1;
                }
                loop {
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                    if self.Lexer_isSpace(c) == 0 {
                        break;
                    }
                }
                n = 0;
                loop {
                    digit = c - b'0' as i32;
                    if n > (2147483647 - digit) / 10 {
                        break 'err1;
                    }
                    n = n * 10 + digit;
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                    if !(c >= b'0' as i32 && c <= b'9' as i32) {
                        break;
                    }
                }
                if self.Lexer_isSpace(c) == 0 {
                    break 'err1;
                }
                if first > 2147483647 - n {
                    break 'err1;
                }
                if first + n > self.external.c.memory.get(this.size()) {
                    newSize = if self.external.c.memory.get(this.size()) != 0 { 2 * self.external.c.memory.get(this.size()) } else { 1024 };
                    while first + n > newSize && newSize > 0 {
                        newSize <<= 1;
                    }
                    if newSize < 0 {
                        break 'err1;
                    }
                    let value = self.greallocn(self.external.c.memory.get(this.entries()).cast::<Void>(), newSize, 16).cast::<XRefEntry>();
                    self.external.c.memory.set(this.entries(), value);
                    i = self.external.c.memory.get(this.size());
                    while i < newSize {
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), -1);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 0);
                        i += 1;
                    }
                    self.external.c.memory.set(this.size(), newSize);
                }
                i = first;
                while i < first + n {
                    loop {
                        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                        if self.Lexer_isSpace(c) == 0 {
                            break;
                        }
                    }
                    off = 0;
                    loop {
                        off = off * 10 + (c - b'0' as i32) as i64;
                        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                        if !(c >= b'0' as i32 && c <= b'9' as i32) {
                            break;
                        }
                    }
                    if self.Lexer_isSpace(c) == 0 {
                        break 'err1;
                    }
                    self.external.c.memory.set(entry.offset(), off);
                    loop {
                        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                        if self.Lexer_isSpace(c) == 0 {
                            break;
                        }
                    }
                    gen_ = 0;
                    loop {
                        gen_ = gen_ * 10 + (c - b'0' as i32);
                        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                        if !(c >= b'0' as i32 && c <= b'9' as i32) {
                            break;
                        }
                    }
                    if self.Lexer_isSpace(c) == 0 {
                        break 'err1;
                    }
                    self.external.c.memory.set(entry.gen_(), gen_);
                    loop {
                        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                        if self.Lexer_isSpace(c) == 0 {
                            break;
                        }
                    }
                    if c == b'n' as i32 {
                        self.external.c.memory.set(entry.type_(), 1);
                    } else if c == b'f' as i32 {
                        self.external.c.memory.set(entry.type_(), 0);
                    } else {
                        break 'err1;
                    }
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
                    if self.Lexer_isSpace(c) == 0 {
                        break 'err1;
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(i).offset()) == -1 {
                        self.external.c.memory.copy(self.external.c.memory.get(this.entries()).at(i), entry);
                        if i == 1 && first == 1 && self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(1).offset()) == 0 && self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(1).gen_()) == 65535 && self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(1).type_()) as i32 == 0 {
                            first = 0;
                            i = first;
                            self.external.c.memory.copy(self.external.c.memory.get(this.entries()), self.external.c.memory.get(this.entries()).at(1));
                            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(1).offset(), -1);
                        }
                        if i > self.external.c.memory.get(this.last()) {
                            self.external.c.memory.set(this.last(), i);
                        }
                    }
                    i += 1;
                }
            }
            self.Object_initNull(obj);
            let value_2 = self.Stream_getPos_virtual(self.external.c.memory.get(this.str()).cast::<Stream>());
            let value_3 = self.BaseStream_makeSubStream_virtual(self.external.c.memory.get(this.str()), value_2, 0, 0, obj);
            let value_4 = self.Lexer_new(Ptr::null(), value_3);
            parser = self.Parser_new(Ptr::null(), value_4, 1);
            self.Parser_getObj(parser, obj, 0, Ptr::null(), 0, 0, 0, 0, 0);
            self.Parser_delete(parser);
            if self.Object_isDict(obj) == 0 {
                self.Object_free(obj);
                break 'err1;
            }
            let value_5 = self.Object_getDict(obj);
            self.Dict_lookupNF(value_5, c!(b"Prev"), obj2);
            if self.Object_isInt(obj2) != 0 {
                let value_6 = self.Object_getInt(obj2) as u32 as i64;
                self.external.c.memory.set(pos, value_6);
                more = 1;
            } else if self.Object_isRef(obj2) != 0 {
                let value_7 = self.Object_getRefNum(obj2) as u32 as i64;
                self.external.c.memory.set(pos, value_7);
                more = 1;
            } else {
                more = 0;
            }
            self.Object_free(obj2);
            if self.Object_isNone(this.trailerDict()) != 0 {
                self.Object_copy(obj, this.trailerDict());
            }
            let value_8 = self.Object_getDict(obj);
            let value_9 = self.Dict_lookup(value_8, c!(b"XRefStm"), obj2, 0);
            if self.Object_isInt(value_9) != 0 {
                let value_10 = self.Object_getInt(obj2) as u32 as i64;
                self.external.c.memory.set(pos2, value_10);
                self.XRef_readXRef(this, pos2, posSet, 1);
                if self.external.c.memory.get(this.ok()) == 0 {
                    self.Object_free(obj2);
                    self.Object_free(obj);
                    break 'err1;
                }
            }
            self.Object_free(obj2);
            self.Object_free(obj);
            let result = more;
            self.external.c.memory.leave(frame);
            return result;
        }
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.leave(frame);
        0
    }

    fn XRef_readXRefStream(&mut self, this: Ptr<XRef>, xrefStr: Ptr<Stream>, pos: Ptr<i64>, hybrid: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let w = self.external.c.memory.local::<i32>(3);
        let obj = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let idx = self.external.c.memory.local::<Object>(1);
        let mut dict: Ptr<Dict> = Ptr::null();
        let mut more: i32 = 0;
        let mut newSize: i32 = 0;
        let mut first: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        self.Object_init(obj);
        self.Object_init(obj2);
        self.Object_init(idx);
        dict = self.Stream_getDict_virtual(xrefStr);
        'err0: {
            'err1: {
                let value = self.Dict_lookupNF(dict, c!(b"Size"), obj);
                if self.Object_isInt(value) == 0 {
                    break 'err1;
                }
                newSize = self.Object_getInt(obj);
                self.Object_free(obj);
                if newSize < 0 {
                    break 'err1;
                }
                if newSize > self.external.c.memory.get(this.size()) {
                    let value_2 = self.greallocn(self.external.c.memory.get(this.entries()).cast::<Void>(), newSize, 16).cast::<XRefEntry>();
                    self.external.c.memory.set(this.entries(), value_2);
                    i = self.external.c.memory.get(this.size());
                    while i < newSize {
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), -1);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 0);
                        i += 1;
                    }
                    self.external.c.memory.set(this.size(), newSize);
                }
                let value_3 = self.Dict_lookupNF(dict, c!(b"W"), obj);
                if self.Object_isArray(value_3) == 0 || self.Object_arrayGetLength(obj) < 3 {
                    break 'err1;
                }
                i = 0;
                while i < 3 {
                    let value_4 = self.Object_arrayGet(obj, i, obj2, 0);
                    if self.Object_isInt(value_4) == 0 {
                        self.Object_free(obj2);
                        break 'err1;
                    }
                    let value_5 = self.Object_getInt(obj2);
                    self.external.c.memory.set(w.at(i), value_5);
                    self.Object_free(obj2);
                    i += 1;
                }
                self.Object_free(obj);
                if self.external.c.memory.get(w) < 0 || self.external.c.memory.get(w) > 8 || self.external.c.memory.get(w.at(1)) < 0 || self.external.c.memory.get(w.at(1)) > 8 || self.external.c.memory.get(w.at(2)) < 0 || self.external.c.memory.get(w.at(2)) > 8 {
                    break 'err0;
                }
                self.Stream_reset_virtual(xrefStr);
                self.Dict_lookupNF(dict, c!(b"Index"), idx);
                if self.Object_isArray(idx) != 0 {
                    i = 0;
                    while i + 1 < self.Object_arrayGetLength(idx) {
                        let value_6 = self.Object_arrayGet(idx, i, obj, 0);
                        if self.Object_isInt(value_6) == 0 {
                            self.Object_free(idx);
                            break 'err1;
                        }
                        first = self.Object_getInt(obj);
                        self.Object_free(obj);
                        let value_7 = self.Object_arrayGet(idx, i + 1, obj, 0);
                        if self.Object_isInt(value_7) == 0 {
                            self.Object_free(idx);
                            break 'err1;
                        }
                        n = self.Object_getInt(obj);
                        self.Object_free(obj);
                        if first < 0 || n < 0 || self.XRef_readXRefStreamSection(this, xrefStr, w, first, n) == 0 {
                            self.Object_free(idx);
                            break 'err0;
                        }
                        i += 2;
                    }
                } else if self.XRef_readXRefStreamSection(this, xrefStr, w, 0, newSize) == 0 {
                    self.Object_free(idx);
                    break 'err0;
                }
                self.Object_free(idx);
                self.Dict_lookupNF(dict, c!(b"Prev"), obj);
                if self.Object_isInt(obj) != 0 {
                    let value_8 = self.Object_getInt(obj) as u32 as i64;
                    self.external.c.memory.set(pos, value_8);
                    more = 1;
                } else {
                    more = 0;
                }
                self.Object_free(obj);
                if self.Object_isNone(this.trailerDict()) != 0 {
                    self.Object_initDict_2(this.trailerDict(), dict);
                }
                let result = more;
                self.external.c.memory.leave(frame);
                return result;
            }
            self.Object_free(obj);
        }
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.leave(frame);
        0
    }

    fn XRefPosSet_drop(&mut self, this: Ptr<XRefPosSet>) {
        self.gfree(self.external.c.memory.get(this.tab()).cast::<Void>());
    }

    fn XRef_constructXRefEntry(&mut self, this: Ptr<XRef>, num: i32, gen_: i32, pos: i64, type_: u32) -> i32 {
        if num >= self.external.c.memory.get(this.size()) {
            let newSize: i32 = num + 1 + 255 & -256;
            if newSize < 0 {
                return 0;
            }
            let value = self.greallocn(self.external.c.memory.get(this.entries()).cast::<Void>(), newSize, 16).cast::<XRefEntry>();
            self.external.c.memory.set(this.entries(), value);
            let mut i: i32 = self.external.c.memory.get(this.size());
            while i < newSize {
                self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), -1);
                self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 0);
                i += 1;
            }
            self.external.c.memory.set(this.size(), newSize);
        }
        if self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(num).type_()) as i32 == 0 || gen_ >= self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(num).gen_()) {
            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(num).offset(), pos);
            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(num).gen_(), gen_);
            self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(num).type_(), type_);
            if num > self.external.c.memory.get(this.last()) {
                self.external.c.memory.set(this.last(), num);
            }
        }
        1
    }

    fn XRefPosSet_find(&mut self, this: Ptr<XRefPosSet>, pos: i64) -> i32 {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut m: i32 = 0;
        a = -1;
        b = self.external.c.memory.get(this.len());
        while b - a > 1 {
            m = (a + b) / 2;
            if self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(m)) < pos {
                a = m;
            } else if self.external.c.memory.get(self.external.c.memory.get(this.tab()).at(m)) > pos {
                b = m;
            } else {
                return m;
            }
        }
        b
    }

    fn XRef_readXRefStreamSection(&mut self, this: Ptr<XRef>, xrefStr: Ptr<Stream>, w: Ptr<i32>, first: i32, n: i32) -> i32 {
        let mut type_: i64 = 0;
        let mut gen_: i64 = 0;
        let mut offset: i64 = 0;
        let mut c: i32 = 0;
        let mut newSize: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if first + n < 0 {
            return 0;
        }
        if first + n > self.external.c.memory.get(this.size()) {
            newSize = if self.external.c.memory.get(this.size()) != 0 { 2 * self.external.c.memory.get(this.size()) } else { 1024 };
            while first + n > newSize && newSize > 0 {
                newSize <<= 1;
            }
            if newSize < 0 {
                return 0;
            }
            let value = self.greallocn(self.external.c.memory.get(this.entries()).cast::<Void>(), newSize, 16).cast::<XRefEntry>();
            self.external.c.memory.set(this.entries(), value);
            i = self.external.c.memory.get(this.size());
            while i < newSize {
                self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), -1);
                self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 0);
                i += 1;
            }
            self.external.c.memory.set(this.size(), newSize);
        }
        i = first;
        while i < first + n {
            if self.external.c.memory.get(w) == 0 {
                type_ = 1;
            } else {
                type_ = 0;
                j = 0;
                while j < self.external.c.memory.get(w) {
                    c = self.Stream_getChar_virtual(xrefStr);
                    if c == -1 {
                        return 0;
                    }
                    type_ = (type_ << 8) + c as i64;
                    j += 1;
                }
            }
            offset = 0;
            j = 0;
            while j < self.external.c.memory.get(w.at(1)) {
                c = self.Stream_getChar_virtual(xrefStr);
                if c == -1 {
                    return 0;
                }
                offset = (offset << 8) + c as i64;
                j += 1;
            }
            if offset < 0 || offset > 9223372036854775807 {
                return 0;
            }
            gen_ = 0;
            j = 0;
            while j < self.external.c.memory.get(w.at(2)) {
                c = self.Stream_getChar_virtual(xrefStr);
                if c == -1 {
                    return 0;
                }
                gen_ = (gen_ << 8) + c as i64;
                j += 1;
            }
            if (gen_ < 0 || gen_ > 2147483647) && type_ != 0 {
                return 0;
            }
            if self.external.c.memory.get(self.external.c.memory.get(this.entries()).at(i).offset()) == -1 {
                match type_ {
                    0 => {
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), offset);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).gen_(), gen_ as i32);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 0);
                    }
                    1 => {
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), offset);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).gen_(), gen_ as i32);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 1);
                    }
                    2 => {
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).offset(), offset);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).gen_(), gen_ as i32);
                        self.external.c.memory.set(self.external.c.memory.get(this.entries()).at(i).type_(), 2);
                    }
                    _ => {
                        return 0;
                    }
                }
                if i > self.external.c.memory.get(this.last()) {
                    self.external.c.memory.set(this.last(), i);
                }
            }
            i += 1;
        }
        1
    }
}
