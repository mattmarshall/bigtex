//! From `CMap`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn CMapCache_delete(&mut self, object: Ptr<CMapCache>) {
        if !object.is_null() {
            self.CMapCache_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn CMapCache_new(&mut self) -> Ptr<CMapCache> {
        let made: Ptr<CMapCache> = self.external.c.memory.malloc(32).cast::<CMapCache>();
        self.CMapCache_init(made);
        made
    }

    fn CMapCache_drop(&mut self, this: Ptr<CMapCache>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 4 {
            if !self.external.c.memory.get(this.cache().at(i)).is_null() {
                self.CMap_decRefCnt(self.external.c.memory.get(this.cache().at(i)));
            }
            i += 1;
        }
    }

    fn CMapCache_init(&mut self, this: Ptr<CMapCache>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 4 {
            self.external.c.memory.set(this.cache().at(i), Ptr::null());
            i += 1;
        }
    }

    pub(crate) fn CMap_decRefCnt(&mut self, this: Ptr<CMap>) {
        let mut done: i32 = 0;
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) - 1);
        done = i32::from(self.external.c.memory.get(this.refCnt()) == 0);
        if done != 0 {
            self.CMap_delete(this);
        }
    }

    fn CMap_delete(&mut self, object: Ptr<CMap>) {
        if !object.is_null() {
            self.CMap_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn CMap_parse(&mut self, cache: Ptr<CMapCache>, collectionA: Ptr<GString>, obj: Ptr<Object>) -> Ptr<CMap> {
        let mut cMap: Ptr<CMap> = Ptr::null();
        let mut cMapNameA: Ptr<GString> = Ptr::null();
        if self.Object_isName(obj) != 0 {
            let value = self.Object_getName(obj);
            cMapNameA = self.GString_new_2(value);
            cMap = self.GlobalParams_getCMap(self.external.c.globalParams, collectionA, cMapNameA);
            if cMap.is_null() {
                self.c_error(1, -1, c!(b"Unknown CMap '{0:t}' for character collection '{1:t}'"), &[cMapNameA.into(), collectionA.into()]);
            }
            self.GString_delete(cMapNameA);
        } else if self.Object_isStream(obj) != 0 {
            let value_2 = self.Object_getStream(obj);
            cMap = self.CMap_parse_3(Ptr::null(), collectionA, value_2);
            if cMap.is_null() {
                self.c_error(1, -1, c!(b"Invalid CMap in Type 0 font"), &[]);
            }
        } else {
            self.c_error(1, -1, c!(b"Invalid Encoding in Type 0 font"), &[]);
            return Ptr::null();
        }
        cMap
    }

    fn CMap_drop(&mut self, this: Ptr<CMap>) {
        self.GString_delete(self.external.c.memory.get(this.collection()));
        if !self.external.c.memory.get(this.cMapName()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.cMapName()));
        }
        if !self.external.c.memory.get(this.vector()).is_null() {
            self.CMap_freeCMapVector(this, self.external.c.memory.get(this.vector()));
        }
    }

    fn CMap_parse_3(&mut self, cache: Ptr<CMapCache>, collectionA: Ptr<GString>, str: Ptr<Stream>) -> Ptr<CMap> {
        let frame = self.external.c.memory.enter();
        let obj1 = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj1);
        let mut cMap: Ptr<CMap> = Ptr::null();
        let value = self.GString_copy(collectionA);
        cMap = self.CMap_new(value, Ptr::null());
        let value_2 = self.Stream_getDict_virtual(str);
        let value_3 = self.Dict_lookup(value_2, c!(b"UseCMap"), obj1, 0);
        if self.Object_isNull(value_3) == 0 {
            self.CMap_useCMap_2(cMap, cache, obj1);
        }
        self.Object_free(obj1);
        self.Stream_reset_virtual(str);
        self.CMap_parse2(cMap, cache, GET_CHAR_FROM_STREAM, str.cast::<Void>());
        self.Stream_close_virtual(str);
        let result = cMap;
        self.external.c.memory.leave(frame);
        result
    }

    fn CMap_freeCMapVector(&mut self, this: Ptr<CMap>, vec: Ptr<CMapVectorEntry>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(vec.at(i).isVector()) != 0 {
                self.CMap_freeCMapVector(this, self.external.c.memory.get(vec.at(i).either().vector()));
            }
            i += 1;
        }
        self.gfree(vec.cast::<Void>());
    }

    pub(crate) fn CMapCache_getCMap(&mut self, this: Ptr<CMapCache>, collection: Ptr<GString>, cMapName: Ptr<GString>) -> Ptr<CMap> {
        let mut cmap: Ptr<CMap> = Ptr::null();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if !self.external.c.memory.get(this.cache()).is_null() && self.CMap_match(self.external.c.memory.get(this.cache()), collection, cMapName) != 0 {
            self.CMap_incRefCnt(self.external.c.memory.get(this.cache()));
            return self.external.c.memory.get(this.cache());
        }
        i = 1;
        while i < 4 {
            if !self.external.c.memory.get(this.cache().at(i)).is_null() && self.CMap_match(self.external.c.memory.get(this.cache().at(i)), collection, cMapName) != 0 {
                cmap = self.external.c.memory.get(this.cache().at(i));
                j = i;
                while j >= 1 {
                    self.external.c.memory.set(this.cache().at(j), self.external.c.memory.get(this.cache().at(j - 1)));
                    j -= 1;
                }
                self.external.c.memory.set(this.cache(), cmap);
                self.CMap_incRefCnt(cmap);
                return cmap;
            }
            i += 1;
        }
        cmap = self.CMap_parse_2(this, collection, cMapName);
        if !cmap.is_null() {
            if !self.external.c.memory.get(this.cache().at(3)).is_null() {
                self.CMap_decRefCnt(self.external.c.memory.get(this.cache().at(3)));
            }
            j = 3;
            while j >= 1 {
                self.external.c.memory.set(this.cache().at(j), self.external.c.memory.get(this.cache().at(j - 1)));
                j -= 1;
            }
            self.external.c.memory.set(this.cache(), cmap);
            self.CMap_incRefCnt(cmap);
            return cmap;
        }
        Ptr::null()
    }

    fn CMap_new(&mut self, collectionA: Ptr<GString>, cMapNameA: Ptr<GString>) -> Ptr<CMap> {
        let made: Ptr<CMap> = self.external.c.memory.malloc(40).cast::<CMap>();
        self.CMap_init(made, collectionA, cMapNameA);
        made
    }

    fn CMap_useCMap_2(&mut self, this: Ptr<CMap>, cache: Ptr<CMapCache>, obj: Ptr<Object>) {
        let mut subCMap: Ptr<CMap> = Ptr::null();
        subCMap = self.CMap_parse(cache, self.external.c.memory.get(this.collection()), obj);
        if subCMap.is_null() {
            return;
        }
        self.external.c.memory.set(this.isIdent(), self.external.c.memory.get(subCMap.isIdent()));
        if !self.external.c.memory.get(subCMap.vector()).is_null() {
            self.CMap_copyVector(this, self.external.c.memory.get(this.vector()), self.external.c.memory.get(subCMap.vector()));
        }
        self.CMap_decRefCnt(subCMap);
    }

    pub(crate) fn getCharFromStream(&mut self, data: Ptr<Void>) -> i32 {
        self.Stream_getChar_virtual(data.cast::<Stream>())
    }

    fn CMap_parse2(&mut self, this: Ptr<CMap>, cache: Ptr<CMapCache>, getCharFunc: Function, data: Ptr<Void>) {
        let frame = self.external.c.memory.enter();
        let tok1 = self.external.c.memory.local::<i8>(256);
        let tok2 = self.external.c.memory.local::<i8>(256);
        let tok3 = self.external.c.memory.local::<i8>(256);
        let n1 = self.external.c.memory.local::<i32>(1);
        let n2 = self.external.c.memory.local::<i32>(1);
        let n3 = self.external.c.memory.local::<i32>(1);
        let start = self.external.c.memory.local::<u32>(1);
        let end = self.external.c.memory.local::<u32>(1);
        let code = self.external.c.memory.local::<u32>(1);
        let mut pst: Ptr<PSTokenizer> = Ptr::null();
        pst = self.PSTokenizer_new(getCharFunc, data);
        self.PSTokenizer_getToken(pst, tok1, 256, n1);
        while self.PSTokenizer_getToken(pst, tok2, 256, n2) != 0 {
            if self.external.c.memory.strcmp(tok2, c!(b"usecmap")) == 0 {
                if self.external.c.memory.get(tok1) as i32 == b'/' as i32 {
                    self.CMap_useCMap(this, cache, tok1.at(1));
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok1, c!(b"/WMode")) == 0 {
                let value = self.external.c.memory.atoi(tok2);
                self.external.c.memory.set(this.wMode(), value);
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok2, c!(b"begincidchar")) == 0 {
                while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                    if self.external.c.memory.strcmp(tok1, c!(b"endcidchar")) == 0 {
                        break;
                    }
                    if self.PSTokenizer_getToken(pst, tok2, 256, n2) == 0 || self.external.c.memory.strcmp(tok2, c!(b"endcidchar")) == 0 {
                        self.c_error(1, -1, c!(b"Illegal entry in cidchar block in CMap"), &[]);
                        break;
                    }
                    if !(self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok1.at(self.external.c.memory.get(n1) - 1)) as i32 == b'>' as i32 && self.external.c.memory.get(n1) >= 4 && self.external.c.memory.get(n1) & 1 == 0) {
                        self.c_error(1, -1, c!(b"Illegal entry in cidchar block in CMap"), &[]);
                        continue;
                    }
                    self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                    if self.external.c.memory.sscanf(tok1.at(1), c!(b"%x"), &[code.into()]) != 1 {
                        self.c_error(1, -1, c!(b"Illegal entry in cidchar block in CMap"), &[]);
                        continue;
                    }
                    self.external.c.memory.set(n1, (self.external.c.memory.get(n1) - 2) / 2);
                    let value_2 = self.external.c.memory.atoi(tok2) as u32;
                    self.CMap_addCIDs(this, self.external.c.memory.get(code), self.external.c.memory.get(code), self.external.c.memory.get(n1) as u32, value_2);
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok2, c!(b"begincidrange")) == 0 {
                while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                    if self.external.c.memory.strcmp(tok1, c!(b"endcidrange")) == 0 {
                        break;
                    }
                    if self.PSTokenizer_getToken(pst, tok2, 256, n2) == 0 || self.external.c.memory.strcmp(tok2, c!(b"endcidrange")) == 0 || self.PSTokenizer_getToken(pst, tok3, 256, n3) == 0 || self.external.c.memory.strcmp(tok3, c!(b"endcidrange")) == 0 {
                        self.c_error(1, -1, c!(b"Illegal entry in cidrange block in CMap"), &[]);
                        break;
                    }
                    if self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok2) as i32 == b'<' as i32 && self.external.c.memory.get(n1) == self.external.c.memory.get(n2) && self.external.c.memory.get(n1) >= 4 && self.external.c.memory.get(n1) & 1 == 0 {
                        self.external.c.memory.set(tok2.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                        self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                        self.external.c.memory.sscanf(tok1.at(1), c!(b"%x"), &[start.into()]);
                        self.external.c.memory.sscanf(tok2.at(1), c!(b"%x"), &[end.into()]);
                        self.external.c.memory.set(n1, (self.external.c.memory.get(n1) - 2) / 2);
                        let value_3 = self.external.c.memory.atoi(tok3) as u32;
                        self.CMap_addCIDs(this, self.external.c.memory.get(start), self.external.c.memory.get(end), self.external.c.memory.get(n1) as u32, value_3);
                    }
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else {
                self.external.c.memory.strcpy(tok1, tok2);
            }
        }
        self.PSTokenizer_delete(pst);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn PSTokenizer_delete(&mut self, object: Ptr<PSTokenizer>) {
        if !object.is_null() {
            self.PSTokenizer_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn CMap_match(&mut self, this: Ptr<CMap>, collectionA: Ptr<GString>, cMapNameA: Ptr<GString>) -> i32 {
        i32::from(self.GString_cmp(self.external.c.memory.get(this.collection()), collectionA) == 0 && self.GString_cmp(self.external.c.memory.get(this.cMapName()), cMapNameA) == 0)
    }

    fn CMap_incRefCnt(&mut self, this: Ptr<CMap>) {
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) + 1);
    }

    fn CMap_parse_2(&mut self, cache: Ptr<CMapCache>, collectionA: Ptr<GString>, cMapNameA: Ptr<GString>) -> Ptr<CMap> {
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut cMap: Ptr<CMap> = Ptr::null();
        f = self.GlobalParams_findCMapFile(self.external.c.globalParams, collectionA, cMapNameA);
        if f.is_null() {
            if self.GString_cmp_2(cMapNameA, c!(b"Identity")) == 0 || self.GString_cmp_2(cMapNameA, c!(b"Identity-H")) == 0 {
                let value = self.GString_copy(collectionA);
                let value_2 = self.GString_copy(cMapNameA);
                return self.CMap_new_2(value, value_2, 0);
            }
            if self.GString_cmp_2(cMapNameA, c!(b"Identity-V")) == 0 {
                let value_3 = self.GString_copy(collectionA);
                let value_4 = self.GString_copy(cMapNameA);
                return self.CMap_new_2(value_3, value_4, 1);
            }
            self.c_error(1, -1, c!(b"Couldn't find '{0:t}' CMap file for '{1:t}' collection"), &[cMapNameA.into(), collectionA.into()]);
            return Ptr::null();
        }
        let value_5 = self.GString_copy(collectionA);
        let value_6 = self.GString_copy(cMapNameA);
        cMap = self.CMap_new(value_5, value_6);
        self.CMap_parse2(cMap, cache, GET_CHAR_FROM_FILE, f.cast::<Void>());
        self.external.c.memory.fclose(f);
        cMap
    }

    fn CMap_init(&mut self, this: Ptr<CMap>, collectionA: Ptr<GString>, cMapNameA: Ptr<GString>) {
        let mut i: i32 = 0;
        self.external.c.memory.set(this.collection(), collectionA);
        self.external.c.memory.set(this.cMapName(), cMapNameA);
        self.external.c.memory.set(this.isIdent(), 0);
        self.external.c.memory.set(this.wMode(), 0);
        let value = self.gmallocn(256, 16).cast::<CMapVectorEntry>();
        self.external.c.memory.set(this.vector(), value);
        i = 0;
        while i < 256 {
            self.external.c.memory.set(self.external.c.memory.get(this.vector()).at(i).isVector(), 0);
            self.external.c.memory.set(self.external.c.memory.get(this.vector()).at(i).either().cid(), 0);
            i += 1;
        }
        self.external.c.memory.set(this.refCnt(), 1);
    }

    fn CMap_copyVector(&mut self, this: Ptr<CMap>, dest: Ptr<CMapVectorEntry>, src: Ptr<CMapVectorEntry>) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(src.at(i).isVector()) != 0 {
                if self.external.c.memory.get(dest.at(i).isVector()) == 0 {
                    self.external.c.memory.set(dest.at(i).isVector(), 1);
                    let value = self.gmallocn(256, 16).cast::<CMapVectorEntry>();
                    self.external.c.memory.set(dest.at(i).either().vector(), value);
                    j = 0;
                    while j < 256 {
                        self.external.c.memory.set(self.external.c.memory.get(dest.at(i).either().vector()).at(j).isVector(), 0);
                        self.external.c.memory.set(self.external.c.memory.get(dest.at(i).either().vector()).at(j).either().cid(), 0);
                        j += 1;
                    }
                }
                self.CMap_copyVector(this, self.external.c.memory.get(dest.at(i).either().vector()), self.external.c.memory.get(src.at(i).either().vector()));
            } else if self.external.c.memory.get(dest.at(i).isVector()) != 0 {
                self.c_error(1, -1, c!(b"Collision in usecmap"), &[]);
            } else {
                self.external.c.memory.set(dest.at(i).either().cid(), self.external.c.memory.get(src.at(i).either().cid()));
            }
            i += 1;
        }
    }

    fn CMap_useCMap(&mut self, this: Ptr<CMap>, cache: Ptr<CMapCache>, useName: Ptr<i8>) {
        let mut useNameStr: Ptr<GString> = Ptr::null();
        let mut subCMap: Ptr<CMap> = Ptr::null();
        useNameStr = self.GString_new_2(useName);
        if !cache.is_null() {
            subCMap = self.CMapCache_getCMap(cache, self.external.c.memory.get(this.collection()), useNameStr);
        } else {
            subCMap = self.GlobalParams_getCMap(self.external.c.globalParams, self.external.c.memory.get(this.collection()), useNameStr);
        }
        self.GString_delete(useNameStr);
        if subCMap.is_null() {
            return;
        }
        self.external.c.memory.set(this.isIdent(), self.external.c.memory.get(subCMap.isIdent()));
        if !self.external.c.memory.get(subCMap.vector()).is_null() {
            self.CMap_copyVector(this, self.external.c.memory.get(this.vector()), self.external.c.memory.get(subCMap.vector()));
        }
        self.CMap_decRefCnt(subCMap);
    }

    fn CMap_addCIDs(&mut self, this: Ptr<CMap>, start: u32, end: u32, nBytes: u32, firstCID: u32) {
        let mut vec: Ptr<CMapVectorEntry> = Ptr::null();
        let mut byte: i32 = 0;
        let mut byte0: i32 = 0;
        let mut byte1: i32 = 0;
        let mut start1: u32 = 0;
        let mut end1: u32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut k: u32 = 0;
        start1 = start & 4294967040;
        end1 = end & 4294967040;
        i = start1;
        while i <= end1 {
            vec = self.external.c.memory.get(this.vector());
            j = nBytes.wrapping_sub(1);
            while j >= 1 {
                byte = (i >> 8_u32.wrapping_mul(j) & 255) as i32;
                if self.external.c.memory.get(vec.at(byte).isVector()) == 0 {
                    self.external.c.memory.set(vec.at(byte).isVector(), 1);
                    let value = self.gmallocn(256, 16).cast::<CMapVectorEntry>();
                    self.external.c.memory.set(vec.at(byte).either().vector(), value);
                    k = 0;
                    while k < 256 {
                        self.external.c.memory.set(self.external.c.memory.get(vec.at(byte).either().vector()).at(k).isVector(), 0);
                        self.external.c.memory.set(self.external.c.memory.get(vec.at(byte).either().vector()).at(k).either().cid(), 0);
                        k = k.wrapping_add(1);
                    }
                }
                vec = self.external.c.memory.get(vec.at(byte).either().vector());
                j = j.wrapping_sub(1);
            }
            byte0 = (if i < start { start & 255 } else { 0 }) as i32;
            byte1 = (if i.wrapping_add(255) > end { end & 255 } else { 255 }) as i32;
            byte = byte0;
            while byte <= byte1 {
                if self.external.c.memory.get(vec.at(byte).isVector()) != 0 {
                    self.c_error(1, -1, c!(b"Invalid CID ({0:x} [{1:d} bytes]) in CMap"), &[i.into(), nBytes.into()]);
                } else {
                    self.external.c.memory.set(vec.at(byte).either().cid(), firstCID.wrapping_add(i.wrapping_add(byte as u32).wrapping_sub(start)));
                }
                byte += 1;
            }
            i = i.wrapping_add(256);
        }
    }

    fn CMap_new_2(&mut self, collectionA: Ptr<GString>, cMapNameA: Ptr<GString>, wModeA: i32) -> Ptr<CMap> {
        let made: Ptr<CMap> = self.external.c.memory.malloc(40).cast::<CMap>();
        self.CMap_init_2(made, collectionA, cMapNameA, wModeA);
        made
    }

    pub(crate) fn getCharFromFile(&mut self, data: Ptr<Void>) -> i32 {
        self.external.c.memory.fgetc(data.cast::<IoFile>())
    }

    fn CMap_init_2(&mut self, this: Ptr<CMap>, collectionA: Ptr<GString>, cMapNameA: Ptr<GString>, wModeA: i32) {
        self.external.c.memory.set(this.collection(), collectionA);
        self.external.c.memory.set(this.cMapName(), cMapNameA);
        self.external.c.memory.set(this.isIdent(), 1);
        self.external.c.memory.set(this.wMode(), wModeA);
        self.external.c.memory.set(this.vector(), Ptr::null());
        self.external.c.memory.set(this.refCnt(), 1);
    }
}
