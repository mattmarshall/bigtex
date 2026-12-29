//! From `Stream`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::run;

impl Tex {
    pub(crate) fn MemStream_makeSubStream(&mut self, this: Ptr<MemStream>, startA: i64, limited: i32, lengthA: i64, dictA: Ptr<Object>) -> Ptr<Stream> {
        let mut subStr: Ptr<MemStream> = Ptr::null();
        let mut newStart: u32 = 0;
        let mut newLength: u32 = 0;
        if startA < self.external.c.memory.get(this.start()) as i64 {
            newStart = self.external.c.memory.get(this.start());
        } else if startA > self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length())) as i64 {
            newStart = self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length()) as i32 as u32);
        } else {
            newStart = startA as i32 as u32;
        }
        if limited == 0 || newStart as i64 + lengthA > self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length())) as i64 {
            newLength = self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length())).wrapping_sub(newStart);
        } else {
            newLength = lengthA as u32;
        }
        subStr = self.MemStream_new(self.external.c.memory.get(this.buf()), newStart, newLength, dictA);
        subStr.cast::<Stream>()
    }

    pub(crate) fn MemStream_reset(&mut self, this: Ptr<MemStream>) {
        self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.buf()).at(self.external.c.memory.get(this.start())));
    }

    pub(crate) fn MemStream_copy(&mut self, this: Ptr<MemStream>) -> Ptr<Stream> {
        let frame = self.external.c.memory.enter();
        let dictA = self.external.c.memory.local::<Object>(1);
        self.Object_init(dictA);
        self.Object_copy(this.cast::<BaseStream>().dict(), dictA);
        let result = self.MemStream_new(self.external.c.memory.get(this.buf()), self.external.c.memory.get(this.start()), self.external.c.memory.get(this.length()), dictA).cast::<Stream>();
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn MemStream_new(&mut self, bufA: Ptr<i8>, startA: u32, lengthA: u32, dictA: Ptr<Object>) -> Ptr<MemStream> {
        let made: Ptr<MemStream> = self.external.c.memory.malloc(64).cast::<MemStream>();
        self.MemStream_init(made, bufA, startA, lengthA, dictA);
        made
    }

    pub(crate) fn MemStream_drop(&mut self, this: Ptr<MemStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 5);
        if self.external.c.memory.get(this.needFree()) != 0 {
            self.gfree(self.external.c.memory.get(this.buf()).cast::<Void>());
        }
        self.BaseStream_drop(this.cast::<BaseStream>());
    }

    pub(crate) fn FileStream_makeSubStream(&mut self, this: Ptr<FileStream>, startA: i64, limitedA: i32, lengthA: i64, dictA: Ptr<Object>) -> Ptr<Stream> {
        self.FileStream_new_2(self.external.c.memory.get(this.f()), startA, limitedA, lengthA, dictA).cast::<Stream>()
    }

    pub(crate) fn FileStream_reset(&mut self, this: Ptr<FileStream>) {
        let value = this.buf();
        self.external.c.memory.set(this.bufEnd(), value);
        self.external.c.memory.set(this.bufPtr(), value);
        self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.start()));
    }

    pub(crate) fn FileStream_copy(&mut self, this: Ptr<FileStream>) -> Ptr<Stream> {
        let frame = self.external.c.memory.enter();
        let dictA = self.external.c.memory.local::<Object>(1);
        self.Object_init(dictA);
        self.Object_copy(this.cast::<BaseStream>().dict(), dictA);
        let result = self.FileStream_new_2(self.external.c.memory.get(this.f()), self.external.c.memory.get(this.start()), self.external.c.memory.get(this.limited()), self.external.c.memory.get(this.length()), dictA).cast::<Stream>();
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn FileStream_drop(&mut self, this: Ptr<FileStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 4);
        self.SharedFile_free(self.external.c.memory.get(this.f()));
        self.BaseStream_drop(this.cast::<BaseStream>());
    }

    pub(crate) fn FileStream_new(&mut self, fA: Ptr<IoFile>, startA: i64, limitedA: i32, lengthA: i64, dictA: Ptr<Object>) -> Ptr<FileStream> {
        let made: Ptr<FileStream> = self.external.c.memory.malloc(336).cast::<FileStream>();
        self.FileStream_init(made, fA, startA, limitedA, lengthA, dictA);
        made
    }

    pub(crate) fn Stream_getBlock(&mut self, this: Ptr<Stream>, buf: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut c: i32 = 0;
        n = 0;
        while n < size {
            c = self.Stream_getChar_virtual(this);
            if c == -1 {
                break;
            }
            let old = n;
            n += 1;
            self.external.c.memory.set(buf.at(old), c as i8);
        }
        n
    }

    pub(crate) fn MemStream_getBlock(&mut self, this: Ptr<MemStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        if size <= 0 {
            return 0;
        }
        if self.external.c.memory.get(this.bufEnd()).since(self.external.c.memory.get(this.bufPtr())) < size as i64 {
            n = self.external.c.memory.get(this.bufEnd()).since(self.external.c.memory.get(this.bufPtr())) as i32;
        } else {
            n = size;
        }
        self.external.c.memory.memcpy(blk.cast::<Void>(), self.external.c.memory.get(this.bufPtr()).cast::<Void>(), n as u64);
        self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.bufPtr()).at(n));
        n
    }

    pub(crate) fn FileStream_getBlock(&mut self, this: Ptr<FileStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        n = 0;
        while n < size {
            if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) {
                if self.FileStream_fillBuf(this) == 0 {
                    break;
                }
            }
            m = self.external.c.memory.get(this.bufEnd()).since(self.external.c.memory.get(this.bufPtr())) as i32;
            if m > size - n {
                m = size - n;
            }
            self.external.c.memory.memcpy(blk.at(n).cast::<Void>(), self.external.c.memory.get(this.bufPtr()).cast::<Void>(), m as u64);
            self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.bufPtr()).at(m));
            n += m;
        }
        n
    }

    pub(crate) fn Stream_addFilters(&mut self, this: Ptr<Stream>, dict: Ptr<Object>, recursion: i32) -> Ptr<Stream> {
        let frame = self.external.c.memory.enter();
        let obj = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        let params = self.external.c.memory.local::<Object>(1);
        let params2 = self.external.c.memory.local::<Object>(1);
        self.Object_init(obj);
        self.Object_init(obj2);
        self.Object_init(params);
        self.Object_init(params2);
        let mut str: Ptr<Stream> = Ptr::null();
        let mut i: i32 = 0;
        str = this;
        self.Object_dictLookup(dict, c!(b"Filter"), obj, recursion);
        if self.Object_isNull(obj) != 0 {
            self.Object_free(obj);
            self.Object_dictLookup(dict, c!(b"F"), obj, recursion);
        }
        self.Object_dictLookup(dict, c!(b"DecodeParms"), params, recursion);
        if self.Object_isNull(params) != 0 {
            self.Object_free(params);
            self.Object_dictLookup(dict, c!(b"DP"), params, recursion);
        }
        if self.Object_isName(obj) != 0 {
            let value = self.Object_getName(obj);
            str = self.Stream_makeFilter(this, value, str, params, recursion);
        } else if self.Object_isArray(obj) != 0 {
            i = 0;
            while i < self.Object_arrayGetLength(obj) {
                self.Object_arrayGet(obj, i, obj2, recursion);
                if self.Object_isArray(params) != 0 && i < self.Object_arrayGetLength(params) {
                    self.Object_arrayGet(params, i, params2, recursion);
                } else {
                    self.Object_initNull(params2);
                }
                if self.Object_isName(obj2) != 0 {
                    let value_2 = self.Object_getName(obj2);
                    str = self.Stream_makeFilter(this, value_2, str, params2, recursion);
                } else {
                    let value_3 = self.Stream_getPos_virtual(this);
                    self.c_error(1, value_3, c!(b"Bad filter name"), &[]);
                    str = self.EOFStream_new(str).cast::<Stream>();
                }
                self.Object_free(obj2);
                self.Object_free(params2);
                i += 1;
            }
        } else if self.Object_isNull(obj) == 0 {
            let value_4 = self.Stream_getPos_virtual(this);
            self.c_error(1, value_4, c!(b"Bad 'Filter' attribute in stream"), &[]);
        }
        self.Object_free(obj);
        self.Object_free(params);
        let result = str;
        self.external.c.memory.leave(frame);
        result
    }

    fn MemStream_init(&mut self, this: Ptr<MemStream>, bufA: Ptr<i8>, startA: u32, lengthA: u32, dictA: Ptr<Object>) {
        self.BaseStream_init(this.cast::<BaseStream>(), dictA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 5);
        self.external.c.memory.set(this.buf(), bufA);
        self.external.c.memory.set(this.start(), startA);
        self.external.c.memory.set(this.length(), lengthA);
        self.external.c.memory.set(this.bufEnd(), self.external.c.memory.get(this.buf()).at(self.external.c.memory.get(this.start())).at(self.external.c.memory.get(this.length())));
        self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.buf()).at(self.external.c.memory.get(this.start())));
        self.external.c.memory.set(this.needFree(), 0);
    }

    pub(crate) fn FilterStream_drop(&mut self, this: Ptr<FilterStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 3);
        self.Stream_drop(this.cast::<Stream>());
    }

    pub(crate) fn BaseStream_drop(&mut self, this: Ptr<BaseStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 2);
        self.Object_free(this.dict());
        self.Stream_drop(this.cast::<Stream>());
    }

    fn FileStream_new_2(&mut self, fA: Ptr<SharedFile>, startA: i64, limitedA: i32, lengthA: i64, dictA: Ptr<Object>) -> Ptr<FileStream> {
        let made: Ptr<FileStream> = self.external.c.memory.malloc(336).cast::<FileStream>();
        self.FileStream_init_2(made, fA, startA, limitedA, lengthA, dictA);
        made
    }

    pub(crate) fn FileStream_fillBuf(&mut self, this: Ptr<FileStream>) -> i32 {
        let mut n: i32 = 0;
        self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.bufPos()) + self.external.c.memory.get(this.bufEnd()).since(this.buf()) as i32 as i64);
        let value = this.buf();
        self.external.c.memory.set(this.bufEnd(), value);
        self.external.c.memory.set(this.bufPtr(), value);
        if self.external.c.memory.get(this.limited()) != 0 && self.external.c.memory.get(this.bufPos()) >= self.external.c.memory.get(this.start()) + self.external.c.memory.get(this.length()) {
            return 0;
        }
        if self.external.c.memory.get(this.limited()) != 0 && self.external.c.memory.get(this.bufPos()) + 256 > self.external.c.memory.get(this.start()) + self.external.c.memory.get(this.length()) {
            n = (self.external.c.memory.get(this.start()) + self.external.c.memory.get(this.length()) - self.external.c.memory.get(this.bufPos())) as i32;
        } else {
            n = 256;
        }
        n = self.SharedFile_readBlock(self.external.c.memory.get(this.f()), this.buf(), self.external.c.memory.get(this.bufPos()), n);
        self.external.c.memory.set(this.bufEnd(), this.buf().at(n));
        if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) {
            return 0;
        }
        1
    }

    fn SharedFile_free(&mut self, this: Ptr<SharedFile>) {
        let mut newCount: i32 = 0;
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) - 1);
        newCount = self.external.c.memory.get(this.refCnt());
        if newCount == 0 {
            self.SharedFile_delete(this);
        }
    }

    fn FileStream_init(&mut self, this: Ptr<FileStream>, fA: Ptr<IoFile>, startA: i64, limitedA: i32, lengthA: i64, dictA: Ptr<Object>) {
        self.BaseStream_init(this.cast::<BaseStream>(), dictA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 4);
        let value = self.SharedFile_new(fA);
        self.external.c.memory.set(this.f(), value);
        self.external.c.memory.set(this.start(), startA);
        self.external.c.memory.set(this.limited(), limitedA);
        self.external.c.memory.set(this.length(), lengthA);
        let value_2 = this.buf();
        self.external.c.memory.set(this.bufEnd(), value_2);
        self.external.c.memory.set(this.bufPtr(), value_2);
        self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.start()));
    }

    fn Stream_makeFilter(&mut self, this: Ptr<Stream>, name: Ptr<i8>, mut str: Ptr<Stream>, params: Ptr<Object>, recursion: i32) -> Ptr<Stream> {
        let frame = self.external.c.memory.enter();
        let globals = self.external.c.memory.local::<Object>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        let mut pred: i32 = 0;
        let mut colors: i32 = 0;
        let mut bits: i32 = 0;
        let mut early: i32 = 0;
        let mut encoding: i32 = 0;
        let mut endOfLine: i32 = 0;
        let mut byteAlign: i32 = 0;
        let mut endOfBlock: i32 = 0;
        let mut black: i32 = 0;
        let mut columns: i32 = 0;
        let mut rows: i32 = 0;
        let mut colorXform: i32 = 0;
        self.Object_init(globals);
        self.Object_init(obj);
        if self.external.c.memory.strcmp(name, c!(b"ASCIIHexDecode")) == 0 || self.external.c.memory.strcmp(name, c!(b"AHx")) == 0 {
            str = self.ASCIIHexStream_new(str).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"ASCII85Decode")) == 0 || self.external.c.memory.strcmp(name, c!(b"A85")) == 0 {
            str = self.ASCII85Stream_new(str).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"LZWDecode")) == 0 || self.external.c.memory.strcmp(name, c!(b"LZW")) == 0 {
            pred = 1;
            columns = 1;
            colors = 1;
            bits = 8;
            early = 1;
            if self.Object_isDict(params) != 0 {
                self.Object_dictLookup(params, c!(b"Predictor"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    pred = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"Columns"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    columns = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"Colors"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    colors = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"BitsPerComponent"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    bits = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"EarlyChange"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    early = self.Object_getInt(obj);
                }
                self.Object_free(obj);
            }
            str = self.LZWStream_new(str, pred, columns, colors, bits, early).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"RunLengthDecode")) == 0 || self.external.c.memory.strcmp(name, c!(b"RL")) == 0 {
            str = self.RunLengthStream_new(str).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"CCITTFaxDecode")) == 0 || self.external.c.memory.strcmp(name, c!(b"CCF")) == 0 {
            encoding = 0;
            endOfLine = 0;
            byteAlign = 0;
            columns = 1728;
            rows = 0;
            endOfBlock = 1;
            black = 0;
            if self.Object_isDict(params) != 0 {
                self.Object_dictLookup(params, c!(b"K"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    encoding = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"EndOfLine"), obj, recursion);
                if self.Object_isBool(obj) != 0 {
                    endOfLine = self.Object_getBool(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"EncodedByteAlign"), obj, recursion);
                if self.Object_isBool(obj) != 0 {
                    byteAlign = self.Object_getBool(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"Columns"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    columns = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"Rows"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    rows = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"EndOfBlock"), obj, recursion);
                if self.Object_isBool(obj) != 0 {
                    endOfBlock = self.Object_getBool(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"BlackIs1"), obj, recursion);
                if self.Object_isBool(obj) != 0 {
                    black = self.Object_getBool(obj);
                }
                self.Object_free(obj);
            }
            str = self.CCITTFaxStream_new(str, encoding, endOfLine, byteAlign, columns, rows, endOfBlock, black).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"DCTDecode")) == 0 || self.external.c.memory.strcmp(name, c!(b"DCT")) == 0 {
            colorXform = -1;
            if self.Object_isDict(params) != 0 {
                let value = self.Object_dictLookup(params, c!(b"ColorTransform"), obj, recursion);
                if self.Object_isInt(value) != 0 {
                    colorXform = self.Object_getInt(obj);
                }
                self.Object_free(obj);
            }
            str = self.DCTStream_new(str, colorXform).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"FlateDecode")) == 0 || self.external.c.memory.strcmp(name, c!(b"Fl")) == 0 {
            pred = 1;
            columns = 1;
            colors = 1;
            bits = 8;
            if self.Object_isDict(params) != 0 {
                self.Object_dictLookup(params, c!(b"Predictor"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    pred = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"Columns"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    columns = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"Colors"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    colors = self.Object_getInt(obj);
                }
                self.Object_free(obj);
                self.Object_dictLookup(params, c!(b"BitsPerComponent"), obj, recursion);
                if self.Object_isInt(obj) != 0 {
                    bits = self.Object_getInt(obj);
                }
                self.Object_free(obj);
            }
            str = self.FlateStream_new(str, pred, columns, colors, bits).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"JBIG2Decode")) == 0 {
            if self.Object_isDict(params) != 0 {
                self.Object_dictLookup(params, c!(b"JBIG2Globals"), globals, recursion);
            }
            str = self.JBIG2Stream_new(str, globals).cast::<Stream>();
            self.Object_free(globals);
        } else if self.external.c.memory.strcmp(name, c!(b"JPXDecode")) == 0 {
            str = self.JPXStream_new(str).cast::<Stream>();
        } else if self.external.c.memory.strcmp(name, c!(b"Crypt")) == 0 {

        } else {
            let value_2 = self.Stream_getPos_virtual(this);
            self.c_error(1, value_2, c!(b"Unknown filter '{0:s}'"), &[name.into()]);
            str = self.EOFStream_new(str).cast::<Stream>();
        }
        let result = str;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn EOFStream_copy(&mut self, this: Ptr<EOFStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.EOFStream_new(value).cast::<Stream>()
    }

    pub(crate) fn EOFStream_drop(&mut self, this: Ptr<EOFStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 14);
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    fn EOFStream_new(&mut self, strA: Ptr<Stream>) -> Ptr<EOFStream> {
        let made: Ptr<EOFStream> = self.external.c.memory.malloc(16).cast::<EOFStream>();
        self.EOFStream_init(made, strA);
        made
    }

    pub(crate) fn FilterStream_init(&mut self, this: Ptr<FilterStream>, strA: Ptr<Stream>) {
        self.Stream_init(this.cast::<Stream>());
        self.external.c.memory.set(this.cast::<Stream>().class(), 3);
        self.external.c.memory.set(this.str(), strA);
    }

    fn BaseStream_init(&mut self, this: Ptr<BaseStream>, dictA: Ptr<Object>) {
        self.Stream_init(this.cast::<Stream>());
        self.external.c.memory.set(this.cast::<Stream>().class(), 2);
        self.Object_init(this.dict());
        self.external.c.memory.copy(this.dict(), dictA);
    }

    pub(crate) fn Stream_drop(&mut self, this: Ptr<Stream>) {
        self.external.c.memory.set(this.class(), 1);
    }

    fn FileStream_init_2(&mut self, this: Ptr<FileStream>, fA: Ptr<SharedFile>, startA: i64, limitedA: i32, lengthA: i64, dictA: Ptr<Object>) {
        self.BaseStream_init(this.cast::<BaseStream>(), dictA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 4);
        let value = self.SharedFile_copy(fA);
        self.external.c.memory.set(this.f(), value);
        self.external.c.memory.set(this.start(), startA);
        self.external.c.memory.set(this.limited(), limitedA);
        self.external.c.memory.set(this.length(), lengthA);
        let value_2 = this.buf();
        self.external.c.memory.set(this.bufEnd(), value_2);
        self.external.c.memory.set(this.bufPtr(), value_2);
        self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.start()));
    }

    fn SharedFile_readBlock(&mut self, this: Ptr<SharedFile>, buf: Ptr<i8>, pos: i64, size: i32) -> i32 {
        let mut n: i32 = 0;
        self.gfseek(self.external.c.memory.get(this.f()), pos, 0);
        n = self.external.c.memory.fread(buf.cast::<Void>(), 1, size as u64, self.external.c.memory.get(this.f())) as i32;
        n
    }

    fn SharedFile_delete(&mut self, object: Ptr<SharedFile>) {
        if !object.is_null() {
            self.SharedFile_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn SharedFile_new(&mut self, fA: Ptr<IoFile>) -> Ptr<SharedFile> {
        let made: Ptr<SharedFile> = self.external.c.memory.malloc(16).cast::<SharedFile>();
        self.SharedFile_init(made, fA);
        made
    }

    pub(crate) fn MemStream_moveStart(&mut self, this: Ptr<MemStream>, delta: i32) {
        self.external.c.memory.set(this.start(), self.external.c.memory.get(this.start()).wrapping_add(delta as u32));
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()).wrapping_sub(delta as u32));
        self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.buf()).at(self.external.c.memory.get(this.start())));
    }

    pub(crate) fn FileStream_moveStart(&mut self, this: Ptr<FileStream>, delta: i32) {
        self.external.c.memory.set(this.start(), self.external.c.memory.get(this.start()) + delta as i64);
        let value = this.buf();
        self.external.c.memory.set(this.bufEnd(), value);
        self.external.c.memory.set(this.bufPtr(), value);
        self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.start()));
    }

    pub(crate) fn FilterStream_close(&mut self, this: Ptr<FilterStream>) {
        self.Stream_close_virtual(self.external.c.memory.get(this.str()));
    }

    pub(crate) fn MemStream_close(&mut self, this: Ptr<MemStream>) {

    }

    pub(crate) fn Stream_close(&mut self, this: Ptr<Stream>) {

    }

    pub(crate) fn FilterStream_setPos(&mut self, this: Ptr<FilterStream>, pos: i64, dir: i32) {
        self.c_error(7, -1, c!(b"Called setPos() on FilterStream"), &[]);
    }

    pub(crate) fn MemStream_setPos(&mut self, this: Ptr<MemStream>, pos: i64, dir: i32) {
        let mut i: u32 = 0;
        if dir >= 0 {
            i = pos as u32;
        } else if pos > self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length())) as i64 {
            i = 0;
        } else {
            i = (self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length())) as i64 - pos) as u32;
        }
        if i < self.external.c.memory.get(this.start()) {
            i = self.external.c.memory.get(this.start());
        } else if i > self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length())) {
            i = self.external.c.memory.get(this.start()).wrapping_add(self.external.c.memory.get(this.length()));
        }
        self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.buf()).at(i));
    }

    pub(crate) fn FileStream_setPos(&mut self, this: Ptr<FileStream>, pos: i64, dir: i32) {
        let mut size: i64 = 0;
        if dir >= 0 {
            self.external.c.memory.set(this.bufPos(), pos);
        } else {
            size = self.SharedFile_getSize(self.external.c.memory.get(this.f()));
            if pos <= size {
                self.external.c.memory.set(this.bufPos(), size - pos);
            } else {
                self.external.c.memory.set(this.bufPos(), 0);
            }
        }
        let value = this.buf();
        self.external.c.memory.set(this.bufEnd(), value);
        self.external.c.memory.set(this.bufPtr(), value);
    }

    pub(crate) fn ASCIIHexStream_reset(&mut self, this: Ptr<ASCIIHexStream>) {
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.buf(), -1);
        self.external.c.memory.set(this.eof(), 0);
    }

    pub(crate) fn ASCIIHexStream_copy(&mut self, this: Ptr<ASCIIHexStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.ASCIIHexStream_new(value).cast::<Stream>()
    }

    pub(crate) fn ASCIIHexStream_drop(&mut self, this: Ptr<ASCIIHexStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 7);
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn ASCIIHexStream_lookChar(&mut self, this: Ptr<ASCIIHexStream>) -> i32 {
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        let mut x: i32 = 0;
        if self.external.c.memory.get(this.buf()) != -1 {
            return self.external.c.memory.get(this.buf());
        }
        if self.external.c.memory.get(this.eof()) != 0 {
            self.external.c.memory.set(this.buf(), -1);
            return -1;
        }
        loop {
            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if self.external.c.memory.isspace(c1) == 0 {
                break;
            }
        }
        if c1 == b'>' as i32 {
            self.external.c.memory.set(this.eof(), 1);
            self.external.c.memory.set(this.buf(), -1);
            return self.external.c.memory.get(this.buf());
        }
        loop {
            c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if self.external.c.memory.isspace(c2) == 0 {
                break;
            }
        }
        if c2 == b'>' as i32 {
            self.external.c.memory.set(this.eof(), 1);
            c2 = b'0' as i32;
        }
        if c1 >= b'0' as i32 && c1 <= b'9' as i32 {
            x = (c1 - b'0' as i32) << 4;
        } else if c1 >= b'A' as i32 && c1 <= b'F' as i32 {
            x = c1 - b'A' as i32 + 10 << 4;
        } else if c1 >= b'a' as i32 && c1 <= b'f' as i32 {
            x = c1 - b'a' as i32 + 10 << 4;
        } else if c1 == -1 {
            self.external.c.memory.set(this.eof(), 1);
            x = 0;
        } else {
            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value, c!(b"Illegal character <{0:02x}> in ASCIIHex stream"), &[c1.into()]);
            x = 0;
        }
        if c2 >= b'0' as i32 && c2 <= b'9' as i32 {
            x += c2 - b'0' as i32;
        } else if c2 >= b'A' as i32 && c2 <= b'F' as i32 {
            x += c2 - b'A' as i32 + 10;
        } else if c2 >= b'a' as i32 && c2 <= b'f' as i32 {
            x += c2 - b'a' as i32 + 10;
        } else if c2 == -1 {
            self.external.c.memory.set(this.eof(), 1);
            x = 0;
        } else {
            let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_2, c!(b"Illegal character <{0:02x}> in ASCIIHex stream"), &[c2.into()]);
        }
        self.external.c.memory.set(this.buf(), x & 255);
        self.external.c.memory.get(this.buf())
    }

    fn ASCIIHexStream_new(&mut self, strA: Ptr<Stream>) -> Ptr<ASCIIHexStream> {
        let made: Ptr<ASCIIHexStream> = self.external.c.memory.malloc(24).cast::<ASCIIHexStream>();
        self.ASCIIHexStream_init(made, strA);
        made
    }

    pub(crate) fn ASCII85Stream_reset(&mut self, this: Ptr<ASCII85Stream>) {
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.n(), 0);
        self.external.c.memory.set(this.index(), 0);
        self.external.c.memory.set(this.eof(), 0);
    }

    pub(crate) fn ASCII85Stream_copy(&mut self, this: Ptr<ASCII85Stream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.ASCII85Stream_new(value).cast::<Stream>()
    }

    pub(crate) fn ASCII85Stream_drop(&mut self, this: Ptr<ASCII85Stream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 8);
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn ASCII85Stream_lookChar(&mut self, this: Ptr<ASCII85Stream>) -> i32 {
        let mut k: i32 = 0;
        let mut t: u64 = 0;
        if self.external.c.memory.get(this.index()) >= self.external.c.memory.get(this.n()) {
            if self.external.c.memory.get(this.eof()) != 0 {
                return -1;
            }
            self.external.c.memory.set(this.index(), 0);
            loop {
                let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                self.external.c.memory.set(this.c(), value);
                if self.Lexer_isSpace(self.external.c.memory.get(this.c())) == 0 {
                    break;
                }
            }
            if self.external.c.memory.get(this.c()) == b'~' as i32 || self.external.c.memory.get(this.c()) == -1 {
                self.external.c.memory.set(this.eof(), 1);
                self.external.c.memory.set(this.n(), 0);
                return -1;
            } else if self.external.c.memory.get(this.c()) == b'z' as i32 {
                self.external.c.memory.set(this.b().at(3), 0);
                self.external.c.memory.set(this.b().at(2), 0);
                self.external.c.memory.set(this.b().at(1), 0);
                self.external.c.memory.set(this.b(), 0);
                self.external.c.memory.set(this.n(), 4);
            } else {
                k = 1;
                'repeat: while k < 5 {
                    loop {
                        let value_2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                        self.external.c.memory.set(this.c().at(k), value_2);
                        if self.Lexer_isSpace(self.external.c.memory.get(this.c().at(k))) == 0 {
                            break;
                        }
                    }
                    if self.external.c.memory.get(this.c().at(k)) == b'~' as i32 || self.external.c.memory.get(this.c().at(k)) == -1 {
                        break 'repeat;
                    }
                    k += 1;
                }
                self.external.c.memory.set(this.n(), k - 1);
                if k < 5 && (self.external.c.memory.get(this.c().at(k)) == b'~' as i32 || self.external.c.memory.get(this.c().at(k)) == -1) {
                    k += 1;
                    while k < 5 {
                        self.external.c.memory.set(this.c().at(k), 117);
                        k += 1;
                    }
                    self.external.c.memory.set(this.eof(), 1);
                }
                t = 0;
                k = 0;
                while k < 5 {
                    t = t.wrapping_mul(85).wrapping_add((self.external.c.memory.get(this.c().at(k)) - 33) as u64);
                    k += 1;
                }
                k = 3;
                while k >= 0 {
                    self.external.c.memory.set(this.b().at(k), (t & 255) as i32);
                    t >>= 8;
                    k -= 1;
                }
            }
        }
        self.external.c.memory.get(this.b().at(self.external.c.memory.get(this.index())))
    }

    fn ASCII85Stream_new(&mut self, strA: Ptr<Stream>) -> Ptr<ASCII85Stream> {
        let made: Ptr<ASCII85Stream> = self.external.c.memory.malloc(64).cast::<ASCII85Stream>();
        self.ASCII85Stream_init(made, strA);
        made
    }

    pub(crate) fn LZWStream_reset(&mut self, this: Ptr<LZWStream>) {
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        if !self.external.c.memory.get(this.pred()).is_null() {
            self.StreamPredictor_reset(self.external.c.memory.get(this.pred()));
        }
        self.external.c.memory.set(this.eof(), 0);
        self.external.c.memory.set(this.inputBits(), 0);
        self.LZWStream_clearTable(this);
        self.external.c.memory.set(this.totalOut(), 0);
        self.external.c.memory.set(this.totalIn(), 0);
    }

    pub(crate) fn LZWStream_getChar(&mut self, this: Ptr<LZWStream>) -> i32 {
        if !self.external.c.memory.get(this.pred()).is_null() {
            return self.StreamPredictor_getChar(self.external.c.memory.get(this.pred()));
        }
        if self.external.c.memory.get(this.eof()) != 0 {
            return -1;
        }
        if self.external.c.memory.get(this.seqIndex()) >= self.external.c.memory.get(this.seqLength()) {
            if self.LZWStream_processNextCode(this) == 0 {
                return -1;
            }
        }
        let old = self.external.c.memory.get(this.seqIndex());
        self.external.c.memory.set(this.seqIndex(), old + 1);
        self.external.c.memory.get(this.seqBuf().at(old)) as i32
    }

    pub(crate) fn LZWStream_copy(&mut self, this: Ptr<LZWStream>) -> Ptr<Stream> {
        if !self.external.c.memory.get(this.pred()).is_null() {
            let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            let value_2 = self.StreamPredictor_getPredictor(self.external.c.memory.get(this.pred()));
            let value_3 = self.StreamPredictor_getWidth(self.external.c.memory.get(this.pred()));
            let value_4 = self.StreamPredictor_getNComps(self.external.c.memory.get(this.pred()));
            let value_5 = self.StreamPredictor_getNBits(self.external.c.memory.get(this.pred()));
            return self.LZWStream_new(value, value_2, value_3, value_4, value_5, self.external.c.memory.get(this.early())).cast::<Stream>();
        } else {
            let value_6 = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            return self.LZWStream_new(value_6, 1, 0, 0, 0, self.external.c.memory.get(this.early())).cast::<Stream>();
        }
    }

    pub(crate) fn LZWStream_drop(&mut self, this: Ptr<LZWStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 9);
        if !self.external.c.memory.get(this.pred()).is_null() {
            self.StreamPredictor_delete(self.external.c.memory.get(this.pred()));
        }
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn LZWStream_getBlock(&mut self, this: Ptr<LZWStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        if !self.external.c.memory.get(this.pred()).is_null() {
            return self.StreamPredictor_getBlock(self.external.c.memory.get(this.pred()), blk, size);
        }
        if self.external.c.memory.get(this.eof()) != 0 {
            return 0;
        }
        n = 0;
        while n < size {
            if self.external.c.memory.get(this.seqIndex()) >= self.external.c.memory.get(this.seqLength()) {
                if self.LZWStream_processNextCode(this) == 0 {
                    break;
                }
            }
            m = self.external.c.memory.get(this.seqLength()) - self.external.c.memory.get(this.seqIndex());
            if m > size - n {
                m = size - n;
            }
            self.external.c.memory.memcpy(blk.at(n).cast::<Void>(), this.seqBuf().at(self.external.c.memory.get(this.seqIndex())).cast::<Void>(), m as u64);
            self.external.c.memory.set(this.seqIndex(), self.external.c.memory.get(this.seqIndex()) + m);
            n += m;
        }
        n
    }

    pub(crate) fn LZWStream_lookChar(&mut self, this: Ptr<LZWStream>) -> i32 {
        if !self.external.c.memory.get(this.pred()).is_null() {
            return self.StreamPredictor_lookChar(self.external.c.memory.get(this.pred()));
        }
        if self.external.c.memory.get(this.eof()) != 0 {
            return -1;
        }
        if self.external.c.memory.get(this.seqIndex()) >= self.external.c.memory.get(this.seqLength()) {
            if self.LZWStream_processNextCode(this) == 0 {
                return -1;
            }
        }
        self.external.c.memory.get(this.seqBuf().at(self.external.c.memory.get(this.seqIndex()))) as i32
    }

    fn LZWStream_new(&mut self, strA: Ptr<Stream>, predictor: i32, columns: i32, colors: i32, bits: i32, earlyA: i32) -> Ptr<LZWStream> {
        let made: Ptr<LZWStream> = self.external.c.memory.malloc(53352).cast::<LZWStream>();
        self.LZWStream_init(made, strA, predictor, columns, colors, bits, earlyA);
        made
    }

    pub(crate) fn RunLengthStream_reset(&mut self, this: Ptr<RunLengthStream>) {
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        let value = this.buf();
        self.external.c.memory.set(this.bufEnd(), value);
        self.external.c.memory.set(this.bufPtr(), value);
        self.external.c.memory.set(this.eof(), 0);
    }

    pub(crate) fn RunLengthStream_copy(&mut self, this: Ptr<RunLengthStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.RunLengthStream_new(value).cast::<Stream>()
    }

    pub(crate) fn RunLengthStream_drop(&mut self, this: Ptr<RunLengthStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 10);
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn RunLengthStream_getBlock(&mut self, this: Ptr<RunLengthStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        n = 0;
        while n < size {
            if self.external.c.memory.get(this.bufPtr()) >= self.external.c.memory.get(this.bufEnd()) {
                if self.RunLengthStream_fillBuf(this) == 0 {
                    break;
                }
            }
            m = self.external.c.memory.get(this.bufEnd()).since(self.external.c.memory.get(this.bufPtr())) as i32;
            if m > size - n {
                m = size - n;
            }
            self.external.c.memory.memcpy(blk.at(n).cast::<Void>(), self.external.c.memory.get(this.bufPtr()).cast::<Void>(), m as u64);
            self.external.c.memory.set(this.bufPtr(), self.external.c.memory.get(this.bufPtr()).at(m));
            n += m;
        }
        n
    }

    fn RunLengthStream_new(&mut self, strA: Ptr<Stream>) -> Ptr<RunLengthStream> {
        let made: Ptr<RunLengthStream> = self.external.c.memory.malloc(168).cast::<RunLengthStream>();
        self.RunLengthStream_init(made, strA);
        made
    }

    pub(crate) fn CCITTFaxStream_reset(&mut self, this: Ptr<CCITTFaxStream>) {
        let mut code1: i32 = 0;
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.eof(), 0);
        self.external.c.memory.set(this.row(), 0);
        self.external.c.memory.set(this.nextLine2D(), i32::from(self.external.c.memory.get(this.encoding()) < 0));
        self.external.c.memory.set(this.inputBits(), 0);
        self.external.c.memory.set(self.external.c.memory.get(this.codingLine()), self.external.c.memory.get(this.columns()));
        self.external.c.memory.set(this.nextCol(), self.external.c.memory.get(this.columns()));
        self.external.c.memory.set(this.a0i(), 0);
        while {
            code1 = self.CCITTFaxStream_lookBits(this, 12) as i32;
            code1 == 0
        } {
            self.CCITTFaxStream_eatBits(this, 1);
        }
        if code1 == 1 {
            self.CCITTFaxStream_eatBits(this, 12);
            self.external.c.memory.set(this.endOfLine(), 1);
        }
        if self.external.c.memory.get(this.encoding()) > 0 {
            let value = i32::from(self.CCITTFaxStream_lookBits(this, 1) == 0);
            self.external.c.memory.set(this.nextLine2D(), value);
            self.CCITTFaxStream_eatBits(this, 1);
        }
    }

    pub(crate) fn CCITTFaxStream_getChar(&mut self, this: Ptr<CCITTFaxStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let bitsNeeded = self.external.c.memory.local::<i32>(1);
        let bitsAvail = self.external.c.memory.local::<i32>(1);
        let mut c: i32 = 0;
        let mut bitsUsed: i32 = 0;
        if self.external.c.memory.get(this.nextCol()) >= self.external.c.memory.get(this.columns()) {
            if self.external.c.memory.get(this.eof()) != 0 {
                self.external.c.memory.leave(frame);
                return -1;
            }
            if self.CCITTFaxStream_readRow(this) == 0 {
                self.external.c.memory.leave(frame);
                return -1;
            }
        }
        self.external.c.memory.set(bitsAvail, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) - self.external.c.memory.get(this.nextCol()));
        if self.external.c.memory.get(bitsAvail) > 8 {
            c = if self.external.c.memory.get(this.a0i()) & 1 != 0 { 0 } else { 255 };
        } else {
            c = 0;
            self.external.c.memory.set(bitsNeeded, 8);
            'repeat: loop {
                bitsUsed = self.external.c.memory.get(if self.external.c.memory.get(bitsAvail) < self.external.c.memory.get(bitsNeeded) { bitsAvail } else { bitsNeeded });
                c <<= bitsUsed;
                if self.external.c.memory.get(this.a0i()) & 1 == 0 {
                    c |= 255_i32 >> 8 - bitsUsed;
                }
                self.external.c.memory.set(bitsAvail, self.external.c.memory.get(bitsAvail) - bitsUsed);
                self.external.c.memory.set(bitsNeeded, self.external.c.memory.get(bitsNeeded) - bitsUsed);
                if self.external.c.memory.get(bitsAvail) == 0 {
                    if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) >= self.external.c.memory.get(this.columns()) {
                        c <<= self.external.c.memory.get(bitsNeeded);
                        break 'repeat;
                    }
                    self.external.c.memory.set(this.a0i(), self.external.c.memory.get(this.a0i()) + 1);
                    self.external.c.memory.set(bitsAvail, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) - self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()) - 1)));
                }
                if !(self.external.c.memory.get(bitsNeeded) > 0) {
                    break;
                }
            }
        }
        self.external.c.memory.set(this.nextCol(), self.external.c.memory.get(this.nextCol()) + 8);
        c ^= self.external.c.memory.get(this.blackXOR());
        let result = c;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn CCITTFaxStream_copy(&mut self, this: Ptr<CCITTFaxStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.CCITTFaxStream_new(value, self.external.c.memory.get(this.encoding()), self.external.c.memory.get(this.endOfLine()), self.external.c.memory.get(this.byteAlign()), self.external.c.memory.get(this.columns()), self.external.c.memory.get(this.rows()), self.external.c.memory.get(this.endOfBlock()), self.external.c.memory.get(this.black())).cast::<Stream>()
    }

    pub(crate) fn CCITTFaxStream_drop(&mut self, this: Ptr<CCITTFaxStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 11);
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.gfree(self.external.c.memory.get(this.refLine()).cast::<Void>());
        self.gfree(self.external.c.memory.get(this.codingLine()).cast::<Void>());
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn CCITTFaxStream_getBlock(&mut self, this: Ptr<CCITTFaxStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let bitsAvail = self.external.c.memory.local::<i32>(1);
        let bitsNeeded = self.external.c.memory.local::<i32>(1);
        let mut bytesRead: i32 = 0;
        let mut bitsUsed: i32 = 0;
        let mut byte: i32 = 0;
        let mut c: i32 = 0;
        bytesRead = 0;
        while bytesRead < size {
            if self.external.c.memory.get(this.nextCol()) >= self.external.c.memory.get(this.columns()) {
                if self.external.c.memory.get(this.eof()) != 0 {
                    break;
                }
                if self.CCITTFaxStream_readRow(this) == 0 {
                    break;
                }
            }
            self.external.c.memory.set(bitsAvail, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) - self.external.c.memory.get(this.nextCol()));
            byte = if self.external.c.memory.get(this.a0i()) & 1 != 0 { 0 } else { 255 };
            if self.external.c.memory.get(bitsAvail) > 8 {
                c = byte;
                self.external.c.memory.set(bitsAvail, self.external.c.memory.get(bitsAvail) - 8);
            } else {
                c = 0;
                self.external.c.memory.set(bitsNeeded, 8);
                'repeat: loop {
                    bitsUsed = self.external.c.memory.get(if self.external.c.memory.get(bitsAvail) < self.external.c.memory.get(bitsNeeded) { bitsAvail } else { bitsNeeded });
                    c <<= bitsUsed;
                    c |= byte >> 8 - bitsUsed;
                    self.external.c.memory.set(bitsAvail, self.external.c.memory.get(bitsAvail) - bitsUsed);
                    self.external.c.memory.set(bitsNeeded, self.external.c.memory.get(bitsNeeded) - bitsUsed);
                    if self.external.c.memory.get(bitsAvail) == 0 {
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) >= self.external.c.memory.get(this.columns()) {
                            c <<= self.external.c.memory.get(bitsNeeded);
                            break 'repeat;
                        }
                        self.external.c.memory.set(this.a0i(), self.external.c.memory.get(this.a0i()) + 1);
                        self.external.c.memory.set(bitsAvail, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) - self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()) - 1)));
                        byte ^= 255;
                    }
                    if !(self.external.c.memory.get(bitsNeeded) > 0) {
                        break;
                    }
                }
            }
            self.external.c.memory.set(this.nextCol(), self.external.c.memory.get(this.nextCol()) + 8);
            let old = bytesRead;
            bytesRead += 1;
            self.external.c.memory.set(blk.at(old), (c ^ self.external.c.memory.get(this.blackXOR())) as i8);
        }
        let result = bytesRead;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn CCITTFaxStream_lookChar(&mut self, this: Ptr<CCITTFaxStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let bitsNeeded = self.external.c.memory.local::<i32>(1);
        let bitsAvail = self.external.c.memory.local::<i32>(1);
        let mut c: i32 = 0;
        let mut bitsUsed: i32 = 0;
        let mut i: i32 = 0;
        if self.external.c.memory.get(this.nextCol()) >= self.external.c.memory.get(this.columns()) {
            if self.external.c.memory.get(this.eof()) != 0 {
                self.external.c.memory.leave(frame);
                return -1;
            }
            if self.CCITTFaxStream_readRow(this) == 0 {
                self.external.c.memory.leave(frame);
                return -1;
            }
        }
        self.external.c.memory.set(bitsAvail, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) - self.external.c.memory.get(this.nextCol()));
        if self.external.c.memory.get(bitsAvail) >= 8 {
            c = if self.external.c.memory.get(this.a0i()) & 1 != 0 { 0 } else { 255 };
        } else {
            i = self.external.c.memory.get(this.a0i());
            c = 0;
            self.external.c.memory.set(bitsNeeded, 8);
            'repeat: loop {
                bitsUsed = self.external.c.memory.get(if self.external.c.memory.get(bitsAvail) < self.external.c.memory.get(bitsNeeded) { bitsAvail } else { bitsNeeded });
                c <<= bitsUsed;
                if i & 1 == 0 {
                    c |= 255_i32 >> 8 - bitsUsed;
                }
                self.external.c.memory.set(bitsAvail, self.external.c.memory.get(bitsAvail) - bitsUsed);
                self.external.c.memory.set(bitsNeeded, self.external.c.memory.get(bitsNeeded) - bitsUsed);
                if self.external.c.memory.get(bitsAvail) == 0 {
                    if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(i)) >= self.external.c.memory.get(this.columns()) {
                        c <<= self.external.c.memory.get(bitsNeeded);
                        break 'repeat;
                    }
                    i += 1;
                    self.external.c.memory.set(bitsAvail, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(i)) - self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(i - 1)));
                }
                if !(self.external.c.memory.get(bitsNeeded) > 0) {
                    break;
                }
            }
        }
        c ^= self.external.c.memory.get(this.blackXOR());
        let result = c;
        self.external.c.memory.leave(frame);
        result
    }

    fn CCITTFaxStream_new(&mut self, strA: Ptr<Stream>, encodingA: i32, endOfLineA: i32, byteAlignA: i32, columnsA: i32, rowsA: i32, endOfBlockA: i32, blackA: i32) -> Ptr<CCITTFaxStream> {
        let made: Ptr<CCITTFaxStream> = self.external.c.memory.malloc(104).cast::<CCITTFaxStream>();
        self.CCITTFaxStream_init(made, strA, encodingA, endOfLineA, byteAlignA, columnsA, rowsA, endOfBlockA, blackA);
        made
    }

    pub(crate) fn DCTStream_reset(&mut self, this: Ptr<DCTStream>) {
        let mut i: i32 = 0;
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.interleaved(), 0);
        self.external.c.memory.set(this.progressive(), 0);
        self.external.c.memory.set(this.height(), 0);
        self.external.c.memory.set(this.width(), 0);
        self.external.c.memory.set(this.numComps(), 0);
        self.external.c.memory.set(this.numQuantTables(), 0);
        self.external.c.memory.set(this.numDCHuffTables(), 0);
        self.external.c.memory.set(this.numACHuffTables(), 0);
        self.external.c.memory.set(this.gotJFIFMarker(), 0);
        self.external.c.memory.set(this.gotAdobeMarker(), 0);
        self.external.c.memory.set(this.restartInterval(), 0);
        if self.DCTStream_readHeader(this, 1) == 0 {
            self.external.c.memory.set(this.progressive(), 1);
            self.external.c.memory.set(this.y(), self.external.c.memory.get(this.height()));
            self.external.c.memory.set(this.prepared(), 1);
            return;
        }
        if self.external.c.memory.get(this.numComps()) == 1 {
            self.external.c.memory.set(this.compInfo().vSample(), 1);
            self.external.c.memory.set(this.compInfo().hSample(), 1);
        }
        self.external.c.memory.set(this.mcuWidth(), self.external.c.memory.get(this.compInfo().hSample()));
        self.external.c.memory.set(this.mcuHeight(), self.external.c.memory.get(this.compInfo().vSample()));
        i = 1;
        while i < self.external.c.memory.get(this.numComps()) {
            if self.external.c.memory.get(this.compInfo().at(i).hSample()) > self.external.c.memory.get(this.mcuWidth()) {
                self.external.c.memory.set(this.mcuWidth(), self.external.c.memory.get(this.compInfo().at(i).hSample()));
            }
            if self.external.c.memory.get(this.compInfo().at(i).vSample()) > self.external.c.memory.get(this.mcuHeight()) {
                self.external.c.memory.set(this.mcuHeight(), self.external.c.memory.get(this.compInfo().at(i).vSample()));
            }
            i += 1;
        }
        self.external.c.memory.set(this.mcuWidth(), self.external.c.memory.get(this.mcuWidth()) * 8);
        self.external.c.memory.set(this.mcuHeight(), self.external.c.memory.get(this.mcuHeight()) * 8);
        if self.external.c.memory.get(this.colorXform()) == -1 {
            if self.external.c.memory.get(this.numComps()) == 3 {
                if self.external.c.memory.get(this.gotJFIFMarker()) != 0 {
                    self.external.c.memory.set(this.colorXform(), 1);
                } else if self.external.c.memory.get(this.compInfo().id()) == 82 && self.external.c.memory.get(this.compInfo().at(1).id()) == 71 && self.external.c.memory.get(this.compInfo().at(2).id()) == 66 {
                    self.external.c.memory.set(this.colorXform(), 0);
                } else {
                    self.external.c.memory.set(this.colorXform(), 1);
                }
            } else {
                self.external.c.memory.set(this.colorXform(), 0);
            }
        }
        self.external.c.memory.set(this.prepared(), 0);
    }

    pub(crate) fn DCTStream_getChar(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut c: i32 = 0;
        if self.external.c.memory.get(this.prepared()) == 0 {
            self.DCTStream_prepare(this);
        }
        if self.external.c.memory.get(this.progressive()) != 0 || self.external.c.memory.get(this.interleaved()) == 0 {
            if self.external.c.memory.get(this.y()) >= self.external.c.memory.get(this.height()) {
                return -1;
            }
            c = self.external.c.memory.get(self.external.c.memory.get(this.frameBuf().at(self.external.c.memory.get(this.comp()))).at(self.external.c.memory.get(this.y()) * self.external.c.memory.get(this.bufWidth()) + self.external.c.memory.get(this.x())));
            self.external.c.memory.set(this.comp(), self.external.c.memory.get(this.comp()) + 1);
            if self.external.c.memory.get(this.comp()) == self.external.c.memory.get(this.numComps()) {
                self.external.c.memory.set(this.comp(), 0);
                self.external.c.memory.set(this.x(), self.external.c.memory.get(this.x()) + 1);
                if self.external.c.memory.get(this.x()) == self.external.c.memory.get(this.width()) {
                    self.external.c.memory.set(this.x(), 0);
                    self.external.c.memory.set(this.y(), self.external.c.memory.get(this.y()) + 1);
                }
            }
        } else {
            if self.external.c.memory.get(this.rowBufPtr()) == self.external.c.memory.get(this.rowBufEnd()) {
                if self.external.c.memory.get(this.y()) + self.external.c.memory.get(this.mcuHeight()) >= self.external.c.memory.get(this.height()) {
                    return -1;
                }
                self.external.c.memory.set(this.y(), self.external.c.memory.get(this.y()) + self.external.c.memory.get(this.mcuHeight()));
                if self.DCTStream_readMCURow(this) == 0 {
                    self.external.c.memory.set(this.y(), self.external.c.memory.get(this.height()));
                    return -1;
                }
            }
            let old = self.external.c.memory.get(this.rowBufPtr());
            self.external.c.memory.set(this.rowBufPtr(), old.at(1));
            c = self.external.c.memory.get(old) as i32;
        }
        c
    }

    pub(crate) fn DCTStream_copy(&mut self, this: Ptr<DCTStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.DCTStream_new(value, self.external.c.memory.get(this.colorXform())).cast::<Stream>()
    }

    pub(crate) fn DCTStream_drop(&mut self, this: Ptr<DCTStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 12);
        self.Stream_close_virtual(this.cast::<Stream>());
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn DCTStream_getBlock(&mut self, this: Ptr<DCTStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut nRead: i32 = 0;
        let mut nAvail: i32 = 0;
        let mut n: i32 = 0;
        if self.external.c.memory.get(this.prepared()) == 0 {
            self.DCTStream_prepare(this);
        }
        if self.external.c.memory.get(this.progressive()) != 0 || self.external.c.memory.get(this.interleaved()) == 0 {
            if self.external.c.memory.get(this.y()) >= self.external.c.memory.get(this.height()) {
                return 0;
            }
            nRead = 0;
            'repeat: while nRead < size {
                self.external.c.memory.set(blk.at(nRead), self.external.c.memory.get(self.external.c.memory.get(this.frameBuf().at(self.external.c.memory.get(this.comp()))).at(self.external.c.memory.get(this.y()) * self.external.c.memory.get(this.bufWidth()) + self.external.c.memory.get(this.x()))) as i8);
                self.external.c.memory.set(this.comp(), self.external.c.memory.get(this.comp()) + 1);
                if self.external.c.memory.get(this.comp()) == self.external.c.memory.get(this.numComps()) {
                    self.external.c.memory.set(this.comp(), 0);
                    self.external.c.memory.set(this.x(), self.external.c.memory.get(this.x()) + 1);
                    if self.external.c.memory.get(this.x()) == self.external.c.memory.get(this.width()) {
                        self.external.c.memory.set(this.x(), 0);
                        self.external.c.memory.set(this.y(), self.external.c.memory.get(this.y()) + 1);
                        if self.external.c.memory.get(this.y()) >= self.external.c.memory.get(this.height()) {
                            nRead += 1;
                            break 'repeat;
                        }
                    }
                }
                nRead += 1;
            }
        } else {
            nRead = 0;
            while nRead < size {
                if self.external.c.memory.get(this.rowBufPtr()) == self.external.c.memory.get(this.rowBufEnd()) {
                    if self.external.c.memory.get(this.y()) + self.external.c.memory.get(this.mcuHeight()) >= self.external.c.memory.get(this.height()) {
                        break;
                    }
                    self.external.c.memory.set(this.y(), self.external.c.memory.get(this.y()) + self.external.c.memory.get(this.mcuHeight()));
                    if self.DCTStream_readMCURow(this) == 0 {
                        self.external.c.memory.set(this.y(), self.external.c.memory.get(this.height()));
                        break;
                    }
                }
                nAvail = self.external.c.memory.get(this.rowBufEnd()).since(self.external.c.memory.get(this.rowBufPtr())) as i32;
                n = if nAvail < size - nRead { nAvail } else { size - nRead };
                self.external.c.memory.memcpy(blk.at(nRead).cast::<Void>(), self.external.c.memory.get(this.rowBufPtr()).cast::<Void>(), n as u64);
                self.external.c.memory.set(this.rowBufPtr(), self.external.c.memory.get(this.rowBufPtr()).at(n));
                nRead += n;
            }
        }
        nRead
    }

    pub(crate) fn DCTStream_lookChar(&mut self, this: Ptr<DCTStream>) -> i32 {
        if self.external.c.memory.get(this.prepared()) == 0 {
            self.DCTStream_prepare(this);
        }
        if self.external.c.memory.get(this.progressive()) != 0 || self.external.c.memory.get(this.interleaved()) == 0 {
            if self.external.c.memory.get(this.y()) >= self.external.c.memory.get(this.height()) {
                return -1;
            }
            return self.external.c.memory.get(self.external.c.memory.get(this.frameBuf().at(self.external.c.memory.get(this.comp()))).at(self.external.c.memory.get(this.y()) * self.external.c.memory.get(this.bufWidth()) + self.external.c.memory.get(this.x())));
        } else {
            if self.external.c.memory.get(this.rowBufPtr()) == self.external.c.memory.get(this.rowBufEnd()) {
                if self.external.c.memory.get(this.y()) + self.external.c.memory.get(this.mcuHeight()) >= self.external.c.memory.get(this.height()) {
                    return -1;
                }
                if self.DCTStream_readMCURow(this) == 0 {
                    self.external.c.memory.set(this.y(), self.external.c.memory.get(this.height()));
                    return -1;
                }
            }
            return self.external.c.memory.get(self.external.c.memory.get(this.rowBufPtr())) as i32;
        }
    }

    pub(crate) fn DCTStream_close(&mut self, this: Ptr<DCTStream>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 4 {
            self.gfree(self.external.c.memory.get(this.frameBuf().at(i)).cast::<Void>());
            self.external.c.memory.set(this.frameBuf().at(i), Ptr::null());
            i += 1;
        }
        self.gfree(self.external.c.memory.get(this.rowBuf()).cast::<Void>());
        self.external.c.memory.set(this.rowBuf(), Ptr::null());
        self.FilterStream_close(this.cast::<FilterStream>());
    }

    fn DCTStream_new(&mut self, strA: Ptr<Stream>, colorXformA: i32) -> Ptr<DCTStream> {
        let made: Ptr<DCTStream> = self.external.c.memory.malloc(3568).cast::<DCTStream>();
        self.DCTStream_init(made, strA, colorXformA);
        made
    }

    pub(crate) fn FlateStream_reset(&mut self, this: Ptr<FlateStream>) {
        let mut cmf: i32 = 0;
        let mut flg: i32 = 0;
        self.external.c.memory.set(this.index(), 0);
        self.external.c.memory.set(this.remain(), 0);
        self.external.c.memory.set(this.codeBuf(), 0);
        self.external.c.memory.set(this.codeSize(), 0);
        self.external.c.memory.set(this.compressedBlock(), 0);
        self.external.c.memory.set(this.endOfBlock(), 1);
        self.external.c.memory.set(this.eof(), 1);
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        if !self.external.c.memory.get(this.pred()).is_null() {
            self.StreamPredictor_reset(self.external.c.memory.get(this.pred()));
        }
        self.external.c.memory.set(this.eof(), 1);
        self.external.c.memory.set(this.endOfBlock(), 1);
        cmf = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        flg = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.totalIn(), 2);
        self.external.c.memory.set(this.totalOut(), 0);
        if cmf == -1 || flg == -1 {
            return;
        }
        if cmf & 15 != 8 {
            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value, c!(b"Unknown compression method in flate stream"), &[]);
            return;
        }
        if ((cmf << 8) + flg) % 31 != 0 {
            let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_2, c!(b"Bad FCHECK in flate stream"), &[]);
            return;
        }
        if flg & 32 != 0 {
            let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_3, c!(b"FDICT bit set in flate stream"), &[]);
            return;
        }
        self.external.c.memory.set(this.eof(), 0);
    }

    pub(crate) fn FlateStream_getChar(&mut self, this: Ptr<FlateStream>) -> i32 {
        let mut c: i32 = 0;
        if !self.external.c.memory.get(this.pred()).is_null() {
            return self.StreamPredictor_getChar(self.external.c.memory.get(this.pred()));
        }
        while self.external.c.memory.get(this.remain()) == 0 {
            if self.external.c.memory.get(this.endOfBlock()) != 0 && self.external.c.memory.get(this.eof()) != 0 {
                return -1;
            }
            self.FlateStream_readSome(this);
        }
        c = self.external.c.memory.get(this.buf().at(self.external.c.memory.get(this.index()))) as i32;
        self.external.c.memory.set(this.index(), self.external.c.memory.get(this.index()) + 1 & 32767);
        self.external.c.memory.set(this.remain(), self.external.c.memory.get(this.remain()) - 1);
        c
    }

    pub(crate) fn FlateStream_copy(&mut self, this: Ptr<FlateStream>) -> Ptr<Stream> {
        if !self.external.c.memory.get(this.pred()).is_null() {
            let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            let value_2 = self.StreamPredictor_getPredictor(self.external.c.memory.get(this.pred()));
            let value_3 = self.StreamPredictor_getWidth(self.external.c.memory.get(this.pred()));
            let value_4 = self.StreamPredictor_getNComps(self.external.c.memory.get(this.pred()));
            let value_5 = self.StreamPredictor_getNBits(self.external.c.memory.get(this.pred()));
            return self.FlateStream_new(value, value_2, value_3, value_4, value_5).cast::<Stream>();
        } else {
            let value_6 = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            return self.FlateStream_new(value_6, 1, 0, 0, 0).cast::<Stream>();
        }
    }

    pub(crate) fn FlateStream_drop(&mut self, this: Ptr<FlateStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 13);
        if self.external.c.memory.get(this.litCodeTab().codes()) != self.external.c.memory.get(self.external.c.FlateStream_fixedLitCodeTab.codes()) {
            self.gfree(self.external.c.memory.get(this.litCodeTab().codes()).cast::<Void>());
        }
        if self.external.c.memory.get(this.distCodeTab().codes()) != self.external.c.memory.get(self.external.c.FlateStream_fixedDistCodeTab.codes()) {
            self.gfree(self.external.c.memory.get(this.distCodeTab().codes()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.pred()).is_null() {
            self.StreamPredictor_delete(self.external.c.memory.get(this.pred()));
        }
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn FlateStream_getBlock(&mut self, this: Ptr<FlateStream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        if !self.external.c.memory.get(this.pred()).is_null() {
            return self.StreamPredictor_getBlock(self.external.c.memory.get(this.pred()), blk, size);
        }
        n = 0;
        while n < size {
            if self.external.c.memory.get(this.remain()) == 0 {
                if self.external.c.memory.get(this.endOfBlock()) != 0 && self.external.c.memory.get(this.eof()) != 0 {
                    break;
                }
                self.FlateStream_readSome(this);
            }
            k = self.external.c.memory.get(this.remain());
            if size - n < k {
                k = size - n;
            }
            if 32768 - self.external.c.memory.get(this.index()) < k {
                k = 32768 - self.external.c.memory.get(this.index());
            }
            self.external.c.memory.memcpy(blk.at(n).cast::<Void>(), this.buf().at(self.external.c.memory.get(this.index())).cast::<Void>(), k as u64);
            n += k;
            self.external.c.memory.set(this.index(), self.external.c.memory.get(this.index()) + k & 32767);
            self.external.c.memory.set(this.remain(), self.external.c.memory.get(this.remain()) - k);
        }
        n
    }

    pub(crate) fn FlateStream_lookChar(&mut self, this: Ptr<FlateStream>) -> i32 {
        let mut c: i32 = 0;
        if !self.external.c.memory.get(this.pred()).is_null() {
            return self.StreamPredictor_lookChar(self.external.c.memory.get(this.pred()));
        }
        while self.external.c.memory.get(this.remain()) == 0 {
            if self.external.c.memory.get(this.endOfBlock()) != 0 && self.external.c.memory.get(this.eof()) != 0 {
                return -1;
            }
            self.FlateStream_readSome(this);
        }
        c = self.external.c.memory.get(this.buf().at(self.external.c.memory.get(this.index()))) as i32;
        c
    }

    fn FlateStream_new(&mut self, strA: Ptr<Stream>, predictor: i32, columns: i32, colors: i32, bits: i32) -> Ptr<FlateStream> {
        let made: Ptr<FlateStream> = self.external.c.memory.malloc(34152).cast::<FlateStream>();
        self.FlateStream_init(made, strA, predictor, columns, colors, bits);
        made
    }

    fn EOFStream_init(&mut self, this: Ptr<EOFStream>, strA: Ptr<Stream>) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 14);
    }

    fn Stream_init(&mut self, this: Ptr<Stream>) {
        self.external.c.memory.set(this.class(), 1);
    }

    pub(crate) fn EmbedStream_makeSubStream(&mut self, this: Ptr<EmbedStream>, start: i64, limitedA: i32, lengthA: i64, dictA: Ptr<Object>) -> Ptr<Stream> {
        self.c_error(7, -1, c!(b"Called makeSubStream() on EmbedStream"), &[]);
        Ptr::null()
    }

    pub(crate) fn EmbedStream_getChar(&mut self, this: Ptr<EmbedStream>) -> i32 {
        if self.external.c.memory.get(this.limited()) != 0 && self.external.c.memory.get(this.length()) == 0 {
            return -1;
        }
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) - 1);
        self.Stream_getChar_virtual(self.external.c.memory.get(this.str()))
    }

    pub(crate) fn EmbedStream_copy(&mut self, this: Ptr<EmbedStream>) -> Ptr<Stream> {
        let frame = self.external.c.memory.enter();
        let dictA = self.external.c.memory.local::<Object>(1);
        self.Object_init(dictA);
        self.Object_copy(this.cast::<BaseStream>().dict(), dictA);
        let result = self.EmbedStream_new(self.external.c.memory.get(this.str()), dictA, self.external.c.memory.get(this.limited()), self.external.c.memory.get(this.length())).cast::<Stream>();
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn EmbedStream_drop(&mut self, this: Ptr<EmbedStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 6);
        self.BaseStream_drop(this.cast::<BaseStream>());
    }

    pub(crate) fn EmbedStream_getBlock(&mut self, this: Ptr<EmbedStream>, blk: Ptr<i8>, mut size: i32) -> i32 {
        if size <= 0 {
            return 0;
        }
        if self.external.c.memory.get(this.limited()) != 0 && self.external.c.memory.get(this.length()) < size as u32 as i64 {
            size = self.external.c.memory.get(this.length()) as i32;
        }
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) - size as i64);
        self.Stream_getBlock_virtual(self.external.c.memory.get(this.str()), blk, size)
    }

    pub(crate) fn EmbedStream_lookChar(&mut self, this: Ptr<EmbedStream>) -> i32 {
        if self.external.c.memory.get(this.limited()) != 0 && self.external.c.memory.get(this.length()) == 0 {
            return -1;
        }
        self.Stream_lookChar_virtual(self.external.c.memory.get(this.str()))
    }

    pub(crate) fn EmbedStream_moveStart(&mut self, this: Ptr<EmbedStream>, delta: i32) {
        self.c_error(7, -1, c!(b"Called moveStart() on EmbedStream"), &[]);
    }

    pub(crate) fn EmbedStream_setPos(&mut self, this: Ptr<EmbedStream>, pos: i64, dir: i32) {
        self.c_error(7, -1, c!(b"Called setPos() on EmbedStream"), &[]);
    }

    pub(crate) fn EmbedStream_new(&mut self, strA: Ptr<Stream>, dictA: Ptr<Object>, limitedA: i32, lengthA: i64) -> Ptr<EmbedStream> {
        let made: Ptr<EmbedStream> = self.external.c.memory.malloc(48).cast::<EmbedStream>();
        self.EmbedStream_init(made, strA, dictA, limitedA, lengthA);
        made
    }

    pub(crate) fn Stream_discardChars(&mut self, this: Ptr<Stream>, n: u32) -> u32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(4096);
        let mut count: u32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        count = 0;
        while count < n {
            i = n.wrapping_sub(count);
            if i as u64 > 4096 {
                i = 4096;
            }
            j = self.Stream_getBlock_virtual(this, buf, i as i32) as u32;
            count = count.wrapping_add(j);
            if j != i {
                break;
            }
        }
        let result = count;
        self.external.c.memory.leave(frame);
        result
    }

    fn SharedFile_copy(&mut self, this: Ptr<SharedFile>) -> Ptr<SharedFile> {
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) + 1);
        this
    }

    fn SharedFile_drop(&mut self, this: Ptr<SharedFile>) {

    }

    fn SharedFile_init(&mut self, this: Ptr<SharedFile>, fA: Ptr<IoFile>) {
        self.external.c.memory.set(this.f(), fA);
        self.external.c.memory.set(this.refCnt(), 1);
    }

    fn SharedFile_getSize(&mut self, this: Ptr<SharedFile>) -> i64 {
        let mut size: i64 = 0;
        self.gfseek(self.external.c.memory.get(this.f()), 0, 2);
        size = self.gftell(self.external.c.memory.get(this.f()));
        size
    }

    fn ASCIIHexStream_init(&mut self, this: Ptr<ASCIIHexStream>, strA: Ptr<Stream>) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 7);
        self.external.c.memory.set(this.buf(), -1);
        self.external.c.memory.set(this.eof(), 0);
    }

    fn ASCII85Stream_init(&mut self, this: Ptr<ASCII85Stream>, strA: Ptr<Stream>) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 8);
        self.external.c.memory.set(this.n(), 0);
        self.external.c.memory.set(this.index(), 0);
        self.external.c.memory.set(this.eof(), 0);
    }

    fn StreamPredictor_reset(&mut self, this: Ptr<StreamPredictor>) {
        self.external.c.memory.memset(self.external.c.memory.get(this.predLine()).cast::<Void>(), 0, self.external.c.memory.get(this.rowBytes()) as u64);
        self.external.c.memory.set(this.predIdx(), self.external.c.memory.get(this.rowBytes()));
    }

    fn LZWStream_clearTable(&mut self, this: Ptr<LZWStream>) {
        self.external.c.memory.set(this.nextCode(), 258);
        self.external.c.memory.set(this.nextBits(), 9);
        self.external.c.memory.set(this.seqLength(), 0);
        self.external.c.memory.set(this.seqIndex(), 0);
        self.external.c.memory.set(this.first(), 1);
    }

    fn StreamPredictor_getChar(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        if self.external.c.memory.get(this.predIdx()) >= self.external.c.memory.get(this.rowBytes()) {
            if self.StreamPredictor_getNextLine(this) == 0 {
                return -1;
            }
        }
        let old = self.external.c.memory.get(this.predIdx());
        self.external.c.memory.set(this.predIdx(), old + 1);
        self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(old)) as i32
    }

    fn LZWStream_processNextCode(&mut self, this: Ptr<LZWStream>) -> i32 {
        let mut code: i32 = 0;
        let mut nextLength: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.eof()) != 0 {
            return 0;
        }
        'start: loop {
            code = self.LZWStream_getCode(this);
            if code == -1 || code == 257 {
                self.external.c.memory.set(this.eof(), 1);
                return 0;
            }
            if code == 256 {
                self.LZWStream_clearTable(this);
                continue 'start;
            }
            break 'start;
        }
        if self.external.c.memory.get(this.nextCode()) >= 4097 {
            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value, c!(b"Bad LZW stream - expected clear-table code"), &[]);
            self.LZWStream_clearTable(this);
        }
        nextLength = self.external.c.memory.get(this.seqLength()) + 1;
        if code < 256 {
            self.external.c.memory.set(this.seqBuf(), code as u8);
            self.external.c.memory.set(this.seqLength(), 1);
        } else if code < self.external.c.memory.get(this.nextCode()) {
            self.external.c.memory.set(this.seqLength(), self.external.c.memory.get(this.table().at(code).length()));
            i = self.external.c.memory.get(this.seqLength()) - 1;
            j = code;
            while i > 0 {
                self.external.c.memory.set(this.seqBuf().at(i), self.external.c.memory.get(this.table().at(j).tail()));
                j = self.external.c.memory.get(this.table().at(j).head());
                i -= 1;
            }
            self.external.c.memory.set(this.seqBuf(), j as u8);
        } else if code == self.external.c.memory.get(this.nextCode()) {
            self.external.c.memory.set(this.seqBuf().at(self.external.c.memory.get(this.seqLength())), self.external.c.memory.get(this.newChar()) as u8);
            self.external.c.memory.set(this.seqLength(), self.external.c.memory.get(this.seqLength()) + 1);
        } else {
            let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_2, c!(b"Bad LZW stream - unexpected code"), &[]);
            self.external.c.memory.set(this.eof(), 1);
            return 0;
        }
        self.external.c.memory.set(this.newChar(), self.external.c.memory.get(this.seqBuf()) as i32);
        if self.external.c.memory.get(this.first()) != 0 {
            self.external.c.memory.set(this.first(), 0);
        } else {
            self.external.c.memory.set(this.table().at(self.external.c.memory.get(this.nextCode())).length(), nextLength);
            self.external.c.memory.set(this.table().at(self.external.c.memory.get(this.nextCode())).head(), self.external.c.memory.get(this.prevCode()));
            self.external.c.memory.set(this.table().at(self.external.c.memory.get(this.nextCode())).tail(), self.external.c.memory.get(this.newChar()) as u8);
            self.external.c.memory.set(this.nextCode(), self.external.c.memory.get(this.nextCode()) + 1);
            if self.external.c.memory.get(this.nextCode()) + self.external.c.memory.get(this.early()) == 512 {
                self.external.c.memory.set(this.nextBits(), 10);
            } else if self.external.c.memory.get(this.nextCode()) + self.external.c.memory.get(this.early()) == 1024 {
                self.external.c.memory.set(this.nextBits(), 11);
            } else if self.external.c.memory.get(this.nextCode()) + self.external.c.memory.get(this.early()) == 2048 {
                self.external.c.memory.set(this.nextBits(), 12);
            }
        }
        self.external.c.memory.set(this.prevCode(), code);
        self.external.c.memory.set(this.totalOut(), self.external.c.memory.get(this.totalOut()).wrapping_add(self.external.c.memory.get(this.seqLength()) as u64));
        if self.external.c.memory.get(this.checkForDecompressionBombs()) != 0 && self.external.c.memory.get(this.totalOut()) > 50000000 && self.external.c.memory.get(this.totalIn()) < self.external.c.memory.get(this.totalOut()) / 200 {
            let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_3, c!(b"Decompression bomb in LZW stream"), &[]);
            self.external.c.memory.set(this.eof(), 1);
            return 0;
        }
        self.external.c.memory.set(this.seqIndex(), 0);
        1
    }

    fn StreamPredictor_getBlock(&mut self, this: Ptr<StreamPredictor>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        n = 0;
        while n < size {
            if self.external.c.memory.get(this.predIdx()) >= self.external.c.memory.get(this.rowBytes()) {
                if self.StreamPredictor_getNextLine(this) == 0 {
                    break;
                }
            }
            m = self.external.c.memory.get(this.rowBytes()) - self.external.c.memory.get(this.predIdx());
            if m > size - n {
                m = size - n;
            }
            self.external.c.memory.memcpy(blk.at(n).cast::<Void>(), self.external.c.memory.get(this.predLine()).at(self.external.c.memory.get(this.predIdx())).cast::<Void>(), m as u64);
            self.external.c.memory.set(this.predIdx(), self.external.c.memory.get(this.predIdx()) + m);
            n += m;
        }
        n
    }

    fn StreamPredictor_lookChar(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        if self.external.c.memory.get(this.predIdx()) >= self.external.c.memory.get(this.rowBytes()) {
            if self.StreamPredictor_getNextLine(this) == 0 {
                return -1;
            }
        }
        self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(self.external.c.memory.get(this.predIdx()))) as i32
    }

    fn LZWStream_init(&mut self, this: Ptr<LZWStream>, strA: Ptr<Stream>, predictor: i32, columns: i32, colors: i32, bits: i32, earlyA: i32) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 9);
        if predictor != 1 {
            let value = self.StreamPredictor_new(this.cast::<Stream>(), predictor, columns, colors, bits);
            self.external.c.memory.set(this.pred(), value);
            if self.StreamPredictor_isOk(self.external.c.memory.get(this.pred())) == 0 {
                self.StreamPredictor_delete(self.external.c.memory.get(this.pred()));
                self.external.c.memory.set(this.pred(), Ptr::null());
            }
        } else {
            self.external.c.memory.set(this.pred(), Ptr::null());
        }
        self.external.c.memory.set(this.early(), earlyA);
        self.external.c.memory.set(this.eof(), 0);
        self.external.c.memory.set(this.inputBits(), 0);
        self.LZWStream_clearTable(this);
        self.external.c.memory.set(this.checkForDecompressionBombs(), 1);
    }

    pub(crate) fn RunLengthStream_fillBuf(&mut self, this: Ptr<RunLengthStream>) -> i32 {
        let mut c: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        if self.external.c.memory.get(this.eof()) != 0 {
            return 0;
        }
        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        if c == 128 || c == -1 {
            self.external.c.memory.set(this.eof(), 1);
            return 0;
        }
        if c < 128 {
            n = c + 1;
            i = 0;
            while i < n {
                let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) as i8;
                self.external.c.memory.set(this.buf().at(i), value);
                i += 1;
            }
        } else {
            n = 257 - c;
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            i = 0;
            while i < n {
                self.external.c.memory.set(this.buf().at(i), c as i8);
                i += 1;
            }
        }
        self.external.c.memory.set(this.bufPtr(), this.buf());
        self.external.c.memory.set(this.bufEnd(), this.buf().at(n));
        1
    }

    fn RunLengthStream_init(&mut self, this: Ptr<RunLengthStream>, strA: Ptr<Stream>) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 10);
        let value = this.buf();
        self.external.c.memory.set(this.bufEnd(), value);
        self.external.c.memory.set(this.bufPtr(), value);
        self.external.c.memory.set(this.eof(), 0);
    }

    fn CCITTFaxStream_lookBits(&mut self, this: Ptr<CCITTFaxStream>, n: i32) -> i16 {
        let mut c: i32 = 0;
        while self.external.c.memory.get(this.inputBits()) < n {
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if c == -1 {
                if self.external.c.memory.get(this.inputBits()) == 0 {
                    return -1;
                }
                return (self.external.c.memory.get(this.inputBuf()) << n - self.external.c.memory.get(this.inputBits()) & 4294967295_u32 >> 32 - n) as i16;
            }
            self.external.c.memory.set(this.inputBuf(), (self.external.c.memory.get(this.inputBuf()) << 8).wrapping_add(c as u32));
            self.external.c.memory.set(this.inputBits(), self.external.c.memory.get(this.inputBits()) + 8);
        }
        (self.external.c.memory.get(this.inputBuf()) >> self.external.c.memory.get(this.inputBits()) - n & 4294967295_u32 >> 32 - n) as i16
    }

    fn CCITTFaxStream_readRow(&mut self, this: Ptr<CCITTFaxStream>) -> i32 {
        let mut code1: i32 = 0;
        let mut code2: i32 = 0;
        let mut code3: i32 = 0;
        let mut b1i: i32 = 0;
        let mut blackPixels: i32 = 0;
        let mut i: i32 = 0;
        let mut gotEOL: i32 = 0;
        if self.external.c.memory.get(this.eof()) != 0 {
            return 0;
        }
        self.external.c.memory.set(this.err(), 0);
        if self.external.c.memory.get(this.nextLine2D()) != 0 {
            i = 0;
            while self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(i)) < self.external.c.memory.get(this.columns()) {
                self.external.c.memory.set(self.external.c.memory.get(this.refLine()).at(i), self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(i)));
                i += 1;
            }
            let old = i;
            i += 1;
            self.external.c.memory.set(self.external.c.memory.get(this.refLine()).at(old), self.external.c.memory.get(this.columns()));
            let old_2 = i;
            i += 1;
            self.external.c.memory.set(self.external.c.memory.get(this.refLine()).at(old_2), self.external.c.memory.get(this.columns()));
            self.external.c.memory.set(self.external.c.memory.get(this.refLine()).at(i), self.external.c.memory.get(this.columns()));
            self.external.c.memory.set(self.external.c.memory.get(this.codingLine()), 0);
            self.external.c.memory.set(this.a0i(), 0);
            b1i = 0;
            blackPixels = 0;
            while self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                code1 = self.CCITTFaxStream_getTwoDimCode(this) as i32;
                match code1 {
                    0 => {
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i + 1)), blackPixels);
                        if self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i + 1)) < self.external.c.memory.get(this.columns()) {
                            b1i += 2;
                        }
                    }
                    1 => {
                        code2 = 0;
                        code1 = code2;
                        if blackPixels != 0 {
                            loop {
                                code3 = self.CCITTFaxStream_getBlackCode(this) as i32;
                                code1 += code3;
                                if !(code3 >= 64) {
                                    break;
                                }
                            }
                            loop {
                                code3 = self.CCITTFaxStream_getWhiteCode(this) as i32;
                                code2 += code3;
                                if !(code3 >= 64) {
                                    break;
                                }
                            }
                        } else {
                            loop {
                                code3 = self.CCITTFaxStream_getWhiteCode(this) as i32;
                                code1 += code3;
                                if !(code3 >= 64) {
                                    break;
                                }
                            }
                            loop {
                                code3 = self.CCITTFaxStream_getBlackCode(this) as i32;
                                code2 += code3;
                                if !(code3 >= 64) {
                                    break;
                                }
                            }
                        }
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) + code1, blackPixels);
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) + code2, blackPixels ^ 1);
                        }
                        while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                            b1i += 2;
                        }
                    }
                    7 => {
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) + 3, blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            b1i += 1;
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    5 => {
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) + 2, blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            b1i += 1;
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    3 => {
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) + 1, blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            b1i += 1;
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    2 => {
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)), blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            b1i += 1;
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    8 => {
                        self.CCITTFaxStream_addPixelsNeg(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) - 3, blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            if b1i > 0 {
                                b1i -= 1;
                            } else {
                                b1i += 1;
                            }
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    6 => {
                        self.CCITTFaxStream_addPixelsNeg(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) - 2, blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            if b1i > 0 {
                                b1i -= 1;
                            } else {
                                b1i += 1;
                            }
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    4 => {
                        self.CCITTFaxStream_addPixelsNeg(this, self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) - 1, blackPixels);
                        blackPixels ^= 1;
                        if self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                            if b1i > 0 {
                                b1i -= 1;
                            } else {
                                b1i += 1;
                            }
                            while self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) && self.external.c.memory.get(self.external.c.memory.get(this.refLine()).at(b1i)) < self.external.c.memory.get(this.columns()) {
                                b1i += 2;
                            }
                        }
                    }
                    -1 => {
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(this.columns()), 0);
                        self.external.c.memory.set(this.err(), 1);
                    }
                    _ => {
                        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value, c!(b"Bad 2D code {0:04x} in CCITTFax stream"), &[code1.into()]);
                        self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(this.columns()), 0);
                        self.external.c.memory.set(this.err(), 1);
                        self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
                    }
                }
            }
        } else {
            self.external.c.memory.set(self.external.c.memory.get(this.codingLine()), 0);
            self.external.c.memory.set(this.a0i(), 0);
            blackPixels = 0;
            while self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) < self.external.c.memory.get(this.columns()) {
                code1 = 0;
                if blackPixels != 0 {
                    loop {
                        code3 = self.CCITTFaxStream_getBlackCode(this) as i32;
                        code1 += code3;
                        if !(code3 >= 64) {
                            break;
                        }
                    }
                } else {
                    loop {
                        code3 = self.CCITTFaxStream_getWhiteCode(this) as i32;
                        code1 += code3;
                        if !(code3 >= 64) {
                            break;
                        }
                    }
                }
                self.CCITTFaxStream_addPixels(this, self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) + code1, blackPixels);
                blackPixels ^= 1;
            }
        }
        gotEOL = 0;
        if self.external.c.memory.get(this.endOfBlock()) == 0 && self.external.c.memory.get(this.row()) == self.external.c.memory.get(this.rows()) - 1 {
            self.external.c.memory.set(this.eof(), 1);
        } else if self.external.c.memory.get(this.endOfLine()) != 0 || self.external.c.memory.get(this.byteAlign()) == 0 {
            code1 = self.CCITTFaxStream_lookBits(this, 12) as i32;
            if self.external.c.memory.get(this.endOfLine()) != 0 {
                while code1 != -1 && code1 != 1 {
                    self.CCITTFaxStream_eatBits(this, 1);
                    code1 = self.CCITTFaxStream_lookBits(this, 12) as i32;
                }
            } else {
                while code1 == 0 {
                    self.CCITTFaxStream_eatBits(this, 1);
                    code1 = self.CCITTFaxStream_lookBits(this, 12) as i32;
                }
            }
            if code1 == 1 {
                self.CCITTFaxStream_eatBits(this, 12);
                gotEOL = 1;
            }
        }
        if self.external.c.memory.get(this.byteAlign()) != 0 && gotEOL == 0 {
            self.external.c.memory.set(this.inputBits(), self.external.c.memory.get(this.inputBits()) & -8);
        }
        if self.CCITTFaxStream_lookBits(this, 1) as i32 == -1 {
            self.external.c.memory.set(this.eof(), 1);
        }
        if self.external.c.memory.get(this.eof()) == 0 && self.external.c.memory.get(this.encoding()) > 0 {
            let value_2 = i32::from(self.CCITTFaxStream_lookBits(this, 1) == 0);
            self.external.c.memory.set(this.nextLine2D(), value_2);
            self.CCITTFaxStream_eatBits(this, 1);
        }
        if self.external.c.memory.get(this.endOfBlock()) != 0 && self.external.c.memory.get(this.endOfLine()) == 0 && self.external.c.memory.get(this.byteAlign()) != 0 {
            code1 = self.CCITTFaxStream_lookBits(this, 24) as i32;
            if code1 == 4097 {
                self.CCITTFaxStream_eatBits(this, 12);
                gotEOL = 1;
            }
        }
        if self.external.c.memory.get(this.endOfBlock()) != 0 && gotEOL != 0 {
            code1 = self.CCITTFaxStream_lookBits(this, 12) as i32;
            if code1 == 1 {
                self.CCITTFaxStream_eatBits(this, 12);
                if self.external.c.memory.get(this.encoding()) > 0 {
                    self.CCITTFaxStream_lookBits(this, 1);
                    self.CCITTFaxStream_eatBits(this, 1);
                }
                if self.external.c.memory.get(this.encoding()) > 0 {
                    i = 0;
                    while i < 4 {
                        code1 = self.CCITTFaxStream_lookBits(this, 12) as i32;
                        if code1 != 1 {
                            let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_3, c!(b"Bad RTC code in CCITTFax stream"), &[]);
                            self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
                        }
                        self.CCITTFaxStream_eatBits(this, 12);
                        if self.external.c.memory.get(this.encoding()) > 0 {
                            self.CCITTFaxStream_lookBits(this, 1);
                            self.CCITTFaxStream_eatBits(this, 1);
                        }
                        i += 1;
                    }
                }
                self.external.c.memory.set(this.eof(), 1);
            }
        } else if self.external.c.memory.get(this.err()) != 0 && self.external.c.memory.get(this.endOfLine()) != 0 {
            while true {
                code1 = self.CCITTFaxStream_lookBits(this, 13) as i32;
                if code1 == -1 {
                    self.external.c.memory.set(this.eof(), 1);
                    return 0;
                }
                if code1 >> 1 == 1 {
                    break;
                }
                self.CCITTFaxStream_eatBits(this, 1);
            }
            self.CCITTFaxStream_eatBits(this, 12);
            if self.external.c.memory.get(this.encoding()) > 0 {
                self.CCITTFaxStream_eatBits(this, 1);
                self.external.c.memory.set(this.nextLine2D(), i32::from(code1 & 1 == 0));
            }
        }
        if self.external.c.memory.get(this.nErrors()) > 1000 {
            let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_4, c!(b"Too many errors in CCITTFaxStream - aborting decode"), &[]);
            self.external.c.memory.set(this.eof(), 1);
            return 0;
        }
        self.external.c.memory.set(this.nextCol(), 0);
        self.external.c.memory.set(this.a0i(), if self.external.c.memory.get(self.external.c.memory.get(this.codingLine())) > 0 { 0 } else { 1 });
        self.external.c.memory.set(this.row(), self.external.c.memory.get(this.row()) + 1);
        1
    }

    fn CCITTFaxStream_init(&mut self, this: Ptr<CCITTFaxStream>, strA: Ptr<Stream>, encodingA: i32, endOfLineA: i32, byteAlignA: i32, columnsA: i32, rowsA: i32, endOfBlockA: i32, blackA: i32) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 11);
        self.external.c.memory.set(this.encoding(), encodingA);
        self.external.c.memory.set(this.endOfLine(), endOfLineA);
        self.external.c.memory.set(this.byteAlign(), byteAlignA);
        self.external.c.memory.set(this.columns(), columnsA);
        if self.external.c.memory.get(this.columns()) < 1 {
            self.external.c.memory.set(this.columns(), 1);
        } else if self.external.c.memory.get(this.columns()) > 2147483644 {
            self.external.c.memory.set(this.columns(), 2147483644);
        }
        self.external.c.memory.set(this.rows(), rowsA);
        self.external.c.memory.set(this.endOfBlock(), endOfBlockA);
        self.external.c.memory.set(this.black(), blackA);
        self.external.c.memory.set(this.blackXOR(), if self.external.c.memory.get(this.black()) != 0 { 255 } else { 0 });
        let value = self.gmallocn(self.external.c.memory.get(this.columns()) + 1, 4).cast::<i32>();
        self.external.c.memory.set(this.codingLine(), value);
        let value_2 = self.gmallocn(self.external.c.memory.get(this.columns()) + 3, 4).cast::<i32>();
        self.external.c.memory.set(this.refLine(), value_2);
        self.external.c.memory.set(this.eof(), 0);
        self.external.c.memory.set(this.row(), 0);
        self.external.c.memory.set(this.nextLine2D(), i32::from(self.external.c.memory.get(this.encoding()) < 0));
        self.external.c.memory.set(this.inputBits(), 0);
        self.external.c.memory.set(self.external.c.memory.get(this.codingLine()), self.external.c.memory.get(this.columns()));
        self.external.c.memory.set(this.nextCol(), self.external.c.memory.get(this.columns()));
        self.external.c.memory.set(this.a0i(), 0);
        self.external.c.memory.set(this.err(), 0);
        self.external.c.memory.set(this.nErrors(), 0);
    }

    fn DCTStream_readHeader(&mut self, this: Ptr<DCTStream>, frame_2: i32) -> i32 {
        let mut doScan: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        doScan = 0;
        while doScan == 0 {
            c = self.DCTStream_readMarker(this);
            match c {
                192 | 193 => {
                    if frame_2 == 0 {
                        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value, c!(b"Invalid DCT marker in scan <{0:02x}>"), &[c.into()]);
                        return 0;
                    }
                    if self.DCTStream_readBaselineSOF(this) == 0 {
                        return 0;
                    }
                }
                194 => {
                    if frame_2 == 0 {
                        let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_2, c!(b"Invalid DCT marker in scan <{0:02x}>"), &[c.into()]);
                        return 0;
                    }
                    if self.DCTStream_readProgressiveSOF(this) == 0 {
                        return 0;
                    }
                }
                196 => {
                    if self.DCTStream_readHuffmanTables(this) == 0 {
                        return 0;
                    }
                }
                216 => {
                    if frame_2 == 0 {
                        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_3, c!(b"Invalid DCT marker in scan <{0:02x}>"), &[c.into()]);
                        return 0;
                    }
                }
                217 => {
                    return 0;
                }
                218 => {
                    if self.DCTStream_readScanInfo(this) == 0 {
                        return 0;
                    }
                    if frame_2 != 0 {
                        self.external.c.memory.set(this.interleaved(), i32::from(self.external.c.memory.get(this.scanInfo().numComps()) == self.external.c.memory.get(this.numComps())));
                    }
                    doScan = 1;
                }
                219 => {
                    if self.DCTStream_readQuantTables(this) == 0 {
                        return 0;
                    }
                }
                221 => {
                    if self.DCTStream_readRestartInterval(this) == 0 {
                        return 0;
                    }
                }
                224 => {
                    if frame_2 == 0 {
                        let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_4, c!(b"Invalid DCT marker in scan <{0:02x}>"), &[c.into()]);
                        return 0;
                    }
                    if self.DCTStream_readJFIFMarker(this) == 0 {
                        return 0;
                    }
                }
                238 => {
                    if frame_2 == 0 {
                        let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_5, c!(b"Invalid DCT marker in scan <{0:02x}>"), &[c.into()]);
                        return 0;
                    }
                    if self.DCTStream_readAdobeMarker(this) == 0 {
                        return 0;
                    }
                }
                -1 => {
                    let value_6 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_6, c!(b"Bad DCT header"), &[]);
                    return 0;
                }
                _ => {
                    if c >= 224 {
                        n = self.DCTStream_read16(this) - 2;
                        self.Stream_discardChars_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), n as u32);
                    } else {
                        let value_7 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_7, c!(b"Unknown DCT marker <{0:02x}>"), &[c.into()]);
                        return 0;
                    }
                }
            }
        }
        i = 0;
        while i < self.external.c.memory.get(this.numComps()) {
            if self.external.c.memory.get(this.compInfo().at(i).quantTable()) >= self.external.c.memory.get(this.numQuantTables()) {
                let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_8, c!(b"Invalid DCT quant table selector"), &[]);
                return 0;
            }
            i += 1;
        }
        1
    }

    fn DCTStream_prepare(&mut self, this: Ptr<DCTStream>) {
        let mut i: i32 = 0;
        if self.external.c.memory.get(this.progressive()) != 0 || self.external.c.memory.get(this.interleaved()) == 0 {
            self.external.c.memory.set(this.bufWidth(), (self.external.c.memory.get(this.width()) + self.external.c.memory.get(this.mcuWidth()) - 1) / self.external.c.memory.get(this.mcuWidth()) * self.external.c.memory.get(this.mcuWidth()));
            self.external.c.memory.set(this.bufHeight(), (self.external.c.memory.get(this.height()) + self.external.c.memory.get(this.mcuHeight()) - 1) / self.external.c.memory.get(this.mcuHeight()) * self.external.c.memory.get(this.mcuHeight()));
            if self.external.c.memory.get(this.bufWidth()) <= 0 || self.external.c.memory.get(this.bufHeight()) <= 0 || self.external.c.memory.get(this.bufWidth()) > 2147483647 / self.external.c.memory.get(this.bufWidth()) / 4 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Invalid image size in DCT stream"), &[]);
                self.external.c.memory.set(this.y(), self.external.c.memory.get(this.height()));
                self.external.c.memory.set(this.prepared(), 1);
                return;
            }
            i = 0;
            while i < self.external.c.memory.get(this.numComps()) {
                let value_2 = self.gmallocn(self.external.c.memory.get(this.bufWidth()) * self.external.c.memory.get(this.bufHeight()), 4).cast::<i32>();
                self.external.c.memory.set(this.frameBuf().at(i), value_2);
                self.external.c.memory.memset(self.external.c.memory.get(this.frameBuf().at(i)).cast::<Void>(), 0, ((self.external.c.memory.get(this.bufWidth()) * self.external.c.memory.get(this.bufHeight())) as u64).wrapping_mul(4));
                i += 1;
            }
            loop {
                self.external.c.memory.set(this.restartMarker(), 208);
                self.DCTStream_restart(this);
                self.DCTStream_readScan(this);
                if self.DCTStream_readHeader(this, 0) == 0 {
                    break;
                }
            }
            self.DCTStream_decodeImage(this);
            self.external.c.memory.set(this.comp(), 0);
            self.external.c.memory.set(this.x(), 0);
            self.external.c.memory.set(this.y(), 0);
        } else {
            if self.external.c.memory.get(this.scanInfo().numComps()) != self.external.c.memory.get(this.numComps()) {
                let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_3, c!(b"Invalid scan in sequential DCT stream"), &[]);
                self.external.c.memory.set(this.y(), self.external.c.memory.get(this.height()));
                self.external.c.memory.set(this.prepared(), 1);
                return;
            }
            self.external.c.memory.set(this.bufWidth(), (self.external.c.memory.get(this.width()) + self.external.c.memory.get(this.mcuWidth()) - 1) / self.external.c.memory.get(this.mcuWidth()) * self.external.c.memory.get(this.mcuWidth()));
            let value_4 = self.gmallocn(self.external.c.memory.get(this.numComps()) * self.external.c.memory.get(this.mcuHeight()), self.external.c.memory.get(this.bufWidth())).cast::<u8>();
            self.external.c.memory.set(this.rowBuf(), value_4);
            let value_5 = self.external.c.memory.get(this.rowBuf());
            self.external.c.memory.set(this.rowBufEnd(), value_5);
            self.external.c.memory.set(this.rowBufPtr(), value_5);
            self.external.c.memory.set(this.y(), -self.external.c.memory.get(this.mcuHeight()));
            self.external.c.memory.set(this.restartMarker(), 208);
            self.DCTStream_restart(this);
        }
        self.external.c.memory.set(this.prepared(), 1);
    }

    fn DCTStream_readMCURow(&mut self, this: Ptr<DCTStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let data1 = self.external.c.memory.local::<i32>(64);
        let data2 = self.external.c.memory.local::<u8>(64);
        let mut p1: Ptr<u8> = Ptr::null();
        let mut p2: Ptr<u8> = Ptr::null();
        let mut pY: i32 = 0;
        let mut pCb: i32 = 0;
        let mut pCr: i32 = 0;
        let mut pR: i32 = 0;
        let mut pG: i32 = 0;
        let mut pB: i32 = 0;
        let mut h: i32 = 0;
        let mut v: i32 = 0;
        let mut horiz: i32 = 0;
        let mut vert: i32 = 0;
        let mut hSub: i32 = 0;
        let mut vSub: i32 = 0;
        let mut x1: i32 = 0;
        let mut x2: i32 = 0;
        let mut y2: i32 = 0;
        let mut x3: i32 = 0;
        let mut y3: i32 = 0;
        let mut x4: i32 = 0;
        let mut y4: i32 = 0;
        let mut x5: i32 = 0;
        let mut y5: i32 = 0;
        let mut cc: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        cc = 0;
        while cc < self.external.c.memory.get(this.numComps()) {
            if self.external.c.memory.get(this.scanInfo().dcHuffTable().at(cc)) >= self.external.c.memory.get(this.numDCHuffTables()) || self.external.c.memory.get(this.scanInfo().acHuffTable().at(cc)) >= self.external.c.memory.get(this.numACHuffTables()) {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad DCT data: invalid Huffman table index"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            if self.external.c.memory.get(this.compInfo().at(cc).quantTable()) > self.external.c.memory.get(this.numQuantTables()) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad DCT data: invalid quant table index"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            cc += 1;
        }
        x1 = 0;
        while x1 < self.external.c.memory.get(this.width()) {
            if self.external.c.memory.get(this.restartInterval()) > 0 && self.external.c.memory.get(this.restartCtr()) == 0 {
                c = self.DCTStream_readMarker(this);
                if c != self.external.c.memory.get(this.restartMarker()) {
                    let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_3, c!(b"Bad DCT data: incorrect restart marker"), &[]);
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                self.external.c.memory.set(this.restartMarker(), self.external.c.memory.get(this.restartMarker()) + 1);
                if self.external.c.memory.get(this.restartMarker()) == 216 {
                    self.external.c.memory.set(this.restartMarker(), 208);
                }
                self.DCTStream_restart(this);
            }
            cc = 0;
            while cc < self.external.c.memory.get(this.numComps()) {
                h = self.external.c.memory.get(this.compInfo().at(cc).hSample());
                v = self.external.c.memory.get(this.compInfo().at(cc).vSample());
                horiz = self.external.c.memory.get(this.mcuWidth()) / h;
                vert = self.external.c.memory.get(this.mcuHeight()) / v;
                hSub = horiz / 8;
                vSub = vert / 8;
                y2 = 0;
                while y2 < self.external.c.memory.get(this.mcuHeight()) {
                    x2 = 0;
                    while x2 < self.external.c.memory.get(this.mcuWidth()) {
                        if self.DCTStream_readDataUnit(this, this.dcHuffTables().at(self.external.c.memory.get(this.scanInfo().dcHuffTable().at(cc))), this.acHuffTables().at(self.external.c.memory.get(this.scanInfo().acHuffTable().at(cc))), this.compInfo().at(cc).prevDC(), data1) == 0 {
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                        self.DCTStream_transformDataUnit(this, this.quantTables().at(self.external.c.memory.get(this.compInfo().at(cc).quantTable())).elements(), data1, data2);
                        if hSub == 1 && vSub == 1 && x1 + x2 + 8 <= self.external.c.memory.get(this.width()) {
                            y3 = 0;
                            i = 0;
                            while y3 < 8 {
                                p1 = self.external.c.memory.get(this.rowBuf()).at(((y2 + y3) * self.external.c.memory.get(this.width()) + (x1 + x2)) * self.external.c.memory.get(this.numComps()) + cc);
                                self.external.c.memory.set(p1, self.external.c.memory.get(data2.at(i)));
                                self.external.c.memory.set(p1.at(self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 1)));
                                self.external.c.memory.set(p1.at(2 * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 2)));
                                self.external.c.memory.set(p1.at(3 * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 3)));
                                self.external.c.memory.set(p1.at(4 * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 4)));
                                self.external.c.memory.set(p1.at(5 * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 5)));
                                self.external.c.memory.set(p1.at(6 * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 6)));
                                self.external.c.memory.set(p1.at(7 * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i + 7)));
                                y3 += 1;
                                i += 8;
                            }
                        } else if hSub == 2 && vSub == 2 && x1 + x2 + 16 <= self.external.c.memory.get(this.width()) {
                            y3 = 0;
                            i = 0;
                            while y3 < 16 {
                                p1 = self.external.c.memory.get(this.rowBuf()).at(((y2 + y3) * self.external.c.memory.get(this.width()) + (x1 + x2)) * self.external.c.memory.get(this.numComps()) + cc);
                                p2 = p1.at(self.external.c.memory.get(this.width()) * self.external.c.memory.get(this.numComps()));
                                let value_4 = self.external.c.memory.get(data2.at(i));
                                self.external.c.memory.set(p2.at(self.external.c.memory.get(this.numComps())), value_4);
                                let value_5 = value_4;
                                self.external.c.memory.set(p2, value_5);
                                let value_6 = value_5;
                                self.external.c.memory.set(p1.at(self.external.c.memory.get(this.numComps())), value_6);
                                self.external.c.memory.set(p1, value_6);
                                let value_7 = self.external.c.memory.get(data2.at(i + 1));
                                self.external.c.memory.set(p2.at(3 * self.external.c.memory.get(this.numComps())), value_7);
                                let value_8 = value_7;
                                self.external.c.memory.set(p2.at(2 * self.external.c.memory.get(this.numComps())), value_8);
                                let value_9 = value_8;
                                self.external.c.memory.set(p1.at(3 * self.external.c.memory.get(this.numComps())), value_9);
                                self.external.c.memory.set(p1.at(2 * self.external.c.memory.get(this.numComps())), value_9);
                                let value_10 = self.external.c.memory.get(data2.at(i + 2));
                                self.external.c.memory.set(p2.at(5 * self.external.c.memory.get(this.numComps())), value_10);
                                let value_11 = value_10;
                                self.external.c.memory.set(p2.at(4 * self.external.c.memory.get(this.numComps())), value_11);
                                let value_12 = value_11;
                                self.external.c.memory.set(p1.at(5 * self.external.c.memory.get(this.numComps())), value_12);
                                self.external.c.memory.set(p1.at(4 * self.external.c.memory.get(this.numComps())), value_12);
                                let value_13 = self.external.c.memory.get(data2.at(i + 3));
                                self.external.c.memory.set(p2.at(7 * self.external.c.memory.get(this.numComps())), value_13);
                                let value_14 = value_13;
                                self.external.c.memory.set(p2.at(6 * self.external.c.memory.get(this.numComps())), value_14);
                                let value_15 = value_14;
                                self.external.c.memory.set(p1.at(7 * self.external.c.memory.get(this.numComps())), value_15);
                                self.external.c.memory.set(p1.at(6 * self.external.c.memory.get(this.numComps())), value_15);
                                let value_16 = self.external.c.memory.get(data2.at(i + 4));
                                self.external.c.memory.set(p2.at(9 * self.external.c.memory.get(this.numComps())), value_16);
                                let value_17 = value_16;
                                self.external.c.memory.set(p2.at(8 * self.external.c.memory.get(this.numComps())), value_17);
                                let value_18 = value_17;
                                self.external.c.memory.set(p1.at(9 * self.external.c.memory.get(this.numComps())), value_18);
                                self.external.c.memory.set(p1.at(8 * self.external.c.memory.get(this.numComps())), value_18);
                                let value_19 = self.external.c.memory.get(data2.at(i + 5));
                                self.external.c.memory.set(p2.at(11 * self.external.c.memory.get(this.numComps())), value_19);
                                let value_20 = value_19;
                                self.external.c.memory.set(p2.at(10 * self.external.c.memory.get(this.numComps())), value_20);
                                let value_21 = value_20;
                                self.external.c.memory.set(p1.at(11 * self.external.c.memory.get(this.numComps())), value_21);
                                self.external.c.memory.set(p1.at(10 * self.external.c.memory.get(this.numComps())), value_21);
                                let value_22 = self.external.c.memory.get(data2.at(i + 6));
                                self.external.c.memory.set(p2.at(13 * self.external.c.memory.get(this.numComps())), value_22);
                                let value_23 = value_22;
                                self.external.c.memory.set(p2.at(12 * self.external.c.memory.get(this.numComps())), value_23);
                                let value_24 = value_23;
                                self.external.c.memory.set(p1.at(13 * self.external.c.memory.get(this.numComps())), value_24);
                                self.external.c.memory.set(p1.at(12 * self.external.c.memory.get(this.numComps())), value_24);
                                let value_25 = self.external.c.memory.get(data2.at(i + 7));
                                self.external.c.memory.set(p2.at(15 * self.external.c.memory.get(this.numComps())), value_25);
                                let value_26 = value_25;
                                self.external.c.memory.set(p2.at(14 * self.external.c.memory.get(this.numComps())), value_26);
                                let value_27 = value_26;
                                self.external.c.memory.set(p1.at(15 * self.external.c.memory.get(this.numComps())), value_27);
                                self.external.c.memory.set(p1.at(14 * self.external.c.memory.get(this.numComps())), value_27);
                                y3 += 2;
                                i += 8;
                            }
                        } else {
                            p1 = self.external.c.memory.get(this.rowBuf()).at((y2 * self.external.c.memory.get(this.width()) + (x1 + x2)) * self.external.c.memory.get(this.numComps()) + cc);
                            i = 0;
                            y3 = 0;
                            y4 = 0;
                            while y3 < 8 {
                                x3 = 0;
                                x4 = 0;
                                while x3 < 8 {
                                    y5 = 0;
                                    while y5 < vSub {
                                        x5 = 0;
                                        while x5 < hSub && x1 + x2 + x4 + x5 < self.external.c.memory.get(this.width()) {
                                            self.external.c.memory.set(p1.at(((y4 + y5) * self.external.c.memory.get(this.width()) + (x4 + x5)) * self.external.c.memory.get(this.numComps())), self.external.c.memory.get(data2.at(i)));
                                            x5 += 1;
                                        }
                                        y5 += 1;
                                    }
                                    i += 1;
                                    x3 += 1;
                                    x4 += hSub;
                                }
                                y3 += 1;
                                y4 += vSub;
                            }
                        }
                        x2 += horiz;
                    }
                    y2 += vert;
                }
                cc += 1;
            }
            self.external.c.memory.set(this.restartCtr(), self.external.c.memory.get(this.restartCtr()) - 1);
            x1 += self.external.c.memory.get(this.mcuWidth());
        }
        if self.external.c.memory.get(this.colorXform()) != 0 {
            if self.external.c.memory.get(this.numComps()) == 3 {
                i = 0;
                p1 = self.external.c.memory.get(this.rowBuf());
                while i < self.external.c.memory.get(this.width()) * self.external.c.memory.get(this.mcuHeight()) {
                    pY = self.external.c.memory.get(p1) as i32;
                    pCb = self.external.c.memory.get(p1.at(1)) as i32 - 128;
                    pCr = self.external.c.memory.get(p1.at(2)) as i32 - 128;
                    pR = (pY << 16) + 91881 * pCr + 32768 >> 16;
                    let value_28 = self.dctClip(pR);
                    self.external.c.memory.set(p1, value_28);
                    pG = (pY << 16) + -22553 * pCb + -46802 * pCr + 32768 >> 16;
                    let value_29 = self.dctClip(pG);
                    self.external.c.memory.set(p1.at(1), value_29);
                    pB = (pY << 16) + 116130 * pCb + 32768 >> 16;
                    let value_30 = self.dctClip(pB);
                    self.external.c.memory.set(p1.at(2), value_30);
                    i += 1;
                    p1 = p1.at(3);
                }
            } else if self.external.c.memory.get(this.numComps()) == 4 {
                i = 0;
                p1 = self.external.c.memory.get(this.rowBuf());
                while i < self.external.c.memory.get(this.width()) * self.external.c.memory.get(this.mcuHeight()) {
                    pY = self.external.c.memory.get(p1) as i32;
                    pCb = self.external.c.memory.get(p1.at(1)) as i32 - 128;
                    pCr = self.external.c.memory.get(p1.at(2)) as i32 - 128;
                    pR = (pY << 16) + 91881 * pCr + 32768 >> 16;
                    let value_31 = (255 - self.dctClip(pR) as i32) as u8;
                    self.external.c.memory.set(p1, value_31);
                    pG = (pY << 16) + -22553 * pCb + -46802 * pCr + 32768 >> 16;
                    let value_32 = (255 - self.dctClip(pG) as i32) as u8;
                    self.external.c.memory.set(p1.at(1), value_32);
                    pB = (pY << 16) + 116130 * pCb + 32768 >> 16;
                    let value_33 = (255 - self.dctClip(pB) as i32) as u8;
                    self.external.c.memory.set(p1.at(2), value_33);
                    i += 1;
                    p1 = p1.at(4);
                }
            }
        }
        self.external.c.memory.set(this.rowBufPtr(), self.external.c.memory.get(this.rowBuf()));
        if self.external.c.memory.get(this.y()) + self.external.c.memory.get(this.mcuHeight()) <= self.external.c.memory.get(this.height()) {
            self.external.c.memory.set(this.rowBufEnd(), self.external.c.memory.get(this.rowBuf()).at(self.external.c.memory.get(this.numComps()) * self.external.c.memory.get(this.width()) * self.external.c.memory.get(this.mcuHeight())));
        } else {
            self.external.c.memory.set(this.rowBufEnd(), self.external.c.memory.get(this.rowBuf()).at(self.external.c.memory.get(this.numComps()) * self.external.c.memory.get(this.width()) * (self.external.c.memory.get(this.height()) - self.external.c.memory.get(this.y()))));
        }
        self.external.c.memory.leave(frame);
        1
    }

    fn DCTStream_init(&mut self, this: Ptr<DCTStream>, strA: Ptr<Stream>, colorXformA: i32) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 12);
        let mut i: i32 = 0;
        self.external.c.memory.set(this.prepared(), 0);
        self.external.c.memory.set(this.colorXform(), colorXformA);
        self.external.c.memory.set(this.interleaved(), 0);
        self.external.c.memory.set(this.progressive(), 0);
        self.external.c.memory.set(this.height(), 0);
        self.external.c.memory.set(this.width(), 0);
        self.external.c.memory.set(this.mcuHeight(), 0);
        self.external.c.memory.set(this.mcuWidth(), 0);
        self.external.c.memory.set(this.numComps(), 0);
        self.external.c.memory.set(this.comp(), 0);
        self.external.c.memory.set(this.y(), 0);
        self.external.c.memory.set(this.x(), 0);
        i = 0;
        while i < 4 {
            self.external.c.memory.set(this.frameBuf().at(i), Ptr::null());
            i += 1;
        }
        self.external.c.memory.set(this.rowBuf(), Ptr::null());
        self.external.c.memory.memset(this.dcHuffTables().cast::<Void>(), 0, 1368);
        self.external.c.memory.memset(this.acHuffTables().cast::<Void>(), 0, 1368);
        self.dctClipInit();
    }

    fn FlateStream_readSome(&mut self, this: Ptr<FlateStream>) {
        let mut code1: i32 = 0;
        let mut code2: i32 = 0;
        let mut len: i32 = 0;
        let mut dist: i32 = 0;
        let mut src: i32 = 0;
        let mut dest: i32 = 0;
        let mut n1: i32 = 0;
        let mut n2: i32 = 0;
        let mut n3: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        if self.external.c.memory.get(this.endOfBlock()) != 0 {
            if self.FlateStream_startBlock(this) == 0 {
                return;
            }
        }
        'err: {
            if self.external.c.memory.get(this.compressedBlock()) != 0 {
                code1 = self.FlateStream_getHuffmanCodeWord(this, this.litCodeTab());
                if code1 == -1 {
                    break 'err;
                }
                if code1 < 256 {
                    self.external.c.memory.set(this.buf().at(self.external.c.memory.get(this.index())), code1 as u8);
                    self.external.c.memory.set(this.remain(), 1);
                } else if code1 == 256 {
                    self.external.c.memory.set(this.endOfBlock(), 1);
                    self.external.c.memory.set(this.remain(), 0);
                } else {
                    code1 -= 257;
                    code2 = self.external.c.memory.get(self.external.c.FlateStream_lengthDecode.at(code1).bits());
                    if code2 > 0 && {
                        code2 = self.FlateStream_getCodeWord(this, code2);
                        code2 == -1
                    } {
                        break 'err;
                    }
                    len = self.external.c.memory.get(self.external.c.FlateStream_lengthDecode.at(code1).first()) + code2;
                    code1 = self.FlateStream_getHuffmanCodeWord(this, this.distCodeTab());
                    if code1 == -1 {
                        break 'err;
                    }
                    code2 = self.external.c.memory.get(self.external.c.FlateStream_distDecode.at(code1).bits());
                    if code2 > 0 && {
                        code2 = self.FlateStream_getCodeWord(this, code2);
                        code2 == -1
                    } {
                        break 'err;
                    }
                    dist = self.external.c.memory.get(self.external.c.FlateStream_distDecode.at(code1).first()) + code2;
                    dest = self.external.c.memory.get(this.index());
                    src = self.external.c.memory.get(this.index()) - dist & 32767;
                    if dest + len <= 32768 {
                        if src + len <= 32768 {
                            k = 0;
                            while k < len {
                                self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                                k += 1;
                            }
                        } else {
                            n1 = 32768 - src;
                            n2 = len - n1;
                            k = 0;
                            while k < n1 {
                                self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                                k += 1;
                            }
                            dest = dest + n1;
                            src = 0;
                            k = 0;
                            while k < n2 {
                                self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                                k += 1;
                            }
                        }
                    } else if src + len <= 32768 {
                        n1 = 32768 - dest;
                        n2 = len - n1;
                        k = 0;
                        while k < n1 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                        dest = 0;
                        src = src + n1;
                        k = 0;
                        while k < n2 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                    } else if src < dest {
                        n1 = 32768 - dest;
                        n2 = dest - src;
                        n3 = len - n1 - n2;
                        k = 0;
                        while k < n1 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                        dest = 0;
                        src = src + n1;
                        k = 0;
                        while k < n2 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                        dest = n2;
                        src = 0;
                        k = 0;
                        while k < n3 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                    } else {
                        n1 = 32768 - src;
                        n2 = src - dest;
                        n3 = len - n1 - n2;
                        k = 0;
                        while k < n1 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                        dest = dest + n1;
                        src = 0;
                        k = 0;
                        while k < n2 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                        dest = 0;
                        src = n2;
                        k = 0;
                        while k < n3 {
                            self.external.c.memory.set(this.buf().at(dest + k), self.external.c.memory.get(this.buf().at(src + k)));
                            k += 1;
                        }
                    }
                    self.external.c.memory.set(this.remain(), len);
                }
            } else {
                len = if self.external.c.memory.get(this.blockLen()) < 32768 { self.external.c.memory.get(this.blockLen()) } else { 32768 };
                i = 0;
                j = self.external.c.memory.get(this.index());
                'repeat: while i < len {
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                    if c == -1 {
                        self.external.c.memory.set(this.eof(), 1);
                        self.external.c.memory.set(this.endOfBlock(), 1);
                        break 'repeat;
                    }
                    self.external.c.memory.set(this.buf().at(j), c as u8);
                    i += 1;
                    j = j + 1 & 32767;
                }
                self.external.c.memory.set(this.remain(), i);
                self.external.c.memory.set(this.blockLen(), self.external.c.memory.get(this.blockLen()) - len);
                if self.external.c.memory.get(this.blockLen()) == 0 {
                    self.external.c.memory.set(this.endOfBlock(), 1);
                }
                self.external.c.memory.set(this.totalIn(), self.external.c.memory.get(this.totalIn()).wrapping_add(self.external.c.memory.get(this.remain()) as u64));
            }
            self.external.c.memory.set(this.totalOut(), self.external.c.memory.get(this.totalOut()).wrapping_add(self.external.c.memory.get(this.remain()) as u64));
            if self.external.c.memory.get(this.checkForDecompressionBombs()) != 0 && self.external.c.memory.get(this.totalOut()) > 50000000 && self.external.c.memory.get(this.totalIn()) < self.external.c.memory.get(this.totalOut()) / 200 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Decompression bomb in flate stream"), &[]);
                self.external.c.memory.set(this.eof(), 1);
                self.external.c.memory.set(this.endOfBlock(), 1);
                self.external.c.memory.set(this.remain(), 0);
            }
            return;
        }
        let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_2, c!(b"Unexpected end of file in flate stream"), &[]);
        self.external.c.memory.set(this.eof(), 1);
        self.external.c.memory.set(this.endOfBlock(), 1);
        self.external.c.memory.set(this.remain(), 0);
    }

    fn FlateStream_init(&mut self, this: Ptr<FlateStream>, strA: Ptr<Stream>, predictor: i32, columns: i32, colors: i32, bits: i32) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 13);
        if predictor != 1 {
            let value = self.StreamPredictor_new(this.cast::<Stream>(), predictor, columns, colors, bits);
            self.external.c.memory.set(this.pred(), value);
            if self.StreamPredictor_isOk(self.external.c.memory.get(this.pred())) == 0 {
                self.StreamPredictor_delete(self.external.c.memory.get(this.pred()));
                self.external.c.memory.set(this.pred(), Ptr::null());
            }
        } else {
            self.external.c.memory.set(this.pred(), Ptr::null());
        }
        self.external.c.memory.set(this.litCodeTab().codes(), Ptr::null());
        self.external.c.memory.set(this.distCodeTab().codes(), Ptr::null());
        self.external.c.memory.memset(this.buf().cast::<Void>(), 0, 32768);
        self.external.c.memory.set(this.checkForDecompressionBombs(), 1);
    }

    fn EmbedStream_init(&mut self, this: Ptr<EmbedStream>, strA: Ptr<Stream>, dictA: Ptr<Object>, limitedA: i32, lengthA: i64) {
        self.BaseStream_init(this.cast::<BaseStream>(), dictA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 6);
        self.external.c.memory.set(this.str(), strA);
        self.external.c.memory.set(this.limited(), limitedA);
        self.external.c.memory.set(this.length(), lengthA);
    }

    pub(crate) fn EmbedStream_getStart(&mut self, this: Ptr<EmbedStream>) -> i64 {
        self.c_error(7, -1, c!(b"Called getStart() on EmbedStream"), &[]);
        0
    }

    fn StreamPredictor_getNextLine(&mut self, this: Ptr<StreamPredictor>) -> i32 {
        let frame = self.external.c.memory.enter();
        let upLeftBuf = self.external.c.memory.local::<u8>(65);
        let mut curPred: i32 = 0;
        let mut left: i32 = 0;
        let mut up: i32 = 0;
        let mut upLeft: i32 = 0;
        let mut p: i32 = 0;
        let mut pa: i32 = 0;
        let mut pb: i32 = 0;
        let mut pc: i32 = 0;
        let mut c: i32 = 0;
        let mut inBuf: u64 = 0;
        let mut outBuf: u64 = 0;
        let mut bitMask: u64 = 0;
        let mut inBits: i32 = 0;
        let mut outBits: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut kk: i32 = 0;
        if self.external.c.memory.get(this.predictor()) >= 10 {
            curPred = self.Stream_getRawChar_virtual(self.external.c.memory.get(this.str()));
            if curPred == -1 {
                self.external.c.memory.leave(frame);
                return 0;
            }
            curPred += 10;
        } else {
            curPred = self.external.c.memory.get(this.predictor());
        }
        self.external.c.memory.memset(upLeftBuf.cast::<Void>(), 0, (self.external.c.memory.get(this.pixBytes()) + 1) as u64);
        i = self.external.c.memory.get(this.pixBytes());
        'repeat: while i < self.external.c.memory.get(this.rowBytes()) {
            j = self.external.c.memory.get(this.pixBytes());
            while j > 0 {
                self.external.c.memory.set(upLeftBuf.at(j), self.external.c.memory.get(upLeftBuf.at(j - 1)));
                j -= 1;
            }
            self.external.c.memory.set(upLeftBuf, self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i)));
            c = self.Stream_getRawChar_virtual(self.external.c.memory.get(this.str()));
            if c == -1 {
                if i > self.external.c.memory.get(this.pixBytes()) {
                    break 'repeat;
                }
                self.external.c.memory.leave(frame);
                return 0;
            }
            match curPred {
                11 => {
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i - self.external.c.memory.get(this.pixBytes()))) as i32 + c) as u8);
                }
                12 => {
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i)) as i32 + c) as u8);
                }
                13 => {
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), ((self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i - self.external.c.memory.get(this.pixBytes()))) as i32 + self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i)) as i32 >> 1) + c) as u8);
                }
                14 => {
                    left = self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i - self.external.c.memory.get(this.pixBytes()))) as i32;
                    up = self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i)) as i32;
                    upLeft = self.external.c.memory.get(upLeftBuf.at(self.external.c.memory.get(this.pixBytes()))) as i32;
                    p = left + up - upLeft;
                    pa = p - left;
                    if pa < 0 {
                        pa = -pa;
                    }
                    pb = p - up;
                    if pb < 0 {
                        pb = -pb;
                    }
                    pc = p - upLeft;
                    if pc < 0 {
                        pc = -pc;
                    }
                    if pa <= pb && pa <= pc {
                        self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (left + c) as u8);
                    } else if pb <= pc {
                        self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (up + c) as u8);
                    } else {
                        self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (upLeft + c) as u8);
                    }
                }
                _ => {
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), c as u8);
                }
            }
            i += 1;
        }
        if self.external.c.memory.get(this.predictor()) == 2 {
            if self.external.c.memory.get(this.nBits()) == 8 {
                i = self.external.c.memory.get(this.pixBytes());
                while i < self.external.c.memory.get(this.rowBytes()) {
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i)) as i32 + self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i - self.external.c.memory.get(this.nComps()))) as i32) as u8);
                    i += 1;
                }
            } else if self.external.c.memory.get(this.nBits()) == 16 {
                i = self.external.c.memory.get(this.pixBytes());
                while i < self.external.c.memory.get(this.rowBytes()) {
                    c = ((self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i)) as i32 + self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i - 2 * self.external.c.memory.get(this.nComps()))) as i32) << 8) + self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i + 1)) as i32 + self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(i + 1 - 2 * self.external.c.memory.get(this.nComps()))) as i32;
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i), (c >> 8) as u8);
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(i + 1), (c & 255) as u8);
                    i += 2;
                }
            } else {
                self.external.c.memory.memset(upLeftBuf.cast::<Void>(), 0, self.external.c.memory.get(this.nComps()) as u64);
                bitMask = ((1_i32 << self.external.c.memory.get(this.nBits())) - 1) as u64;
                outBuf = 0;
                inBuf = outBuf;
                outBits = 0;
                inBits = outBits;
                k = self.external.c.memory.get(this.pixBytes());
                j = k;
                i = 0;
                while i < self.external.c.memory.get(this.width()) {
                    kk = 0;
                    while kk < self.external.c.memory.get(this.nComps()) {
                        if inBits < self.external.c.memory.get(this.nBits()) {
                            let old = j;
                            j += 1;
                            inBuf = inBuf << 8 | (self.external.c.memory.get(self.external.c.memory.get(this.predLine()).at(old)) as i32 & 255) as u64;
                            inBits += 8;
                        }
                        self.external.c.memory.set(upLeftBuf.at(kk), ((self.external.c.memory.get(upLeftBuf.at(kk)) as u64).wrapping_add(inBuf >> inBits - self.external.c.memory.get(this.nBits())) & bitMask) as u8);
                        inBits -= self.external.c.memory.get(this.nBits());
                        outBuf = outBuf << self.external.c.memory.get(this.nBits()) | self.external.c.memory.get(upLeftBuf.at(kk)) as u64;
                        outBits += self.external.c.memory.get(this.nBits());
                        if outBits >= 8 {
                            let old_2 = k;
                            k += 1;
                            self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(old_2), (outBuf >> outBits - 8) as u8);
                            outBits -= 8;
                        }
                        kk += 1;
                    }
                    i += 1;
                }
                if outBits > 0 {
                    let old_3 = k;
                    k += 1;
                    self.external.c.memory.set(self.external.c.memory.get(this.predLine()).at(old_3), (outBuf << 8 - outBits).wrapping_add(inBuf & ((1_i32 << 8 - outBits) - 1) as u64) as u8);
                }
            }
        }
        self.external.c.memory.set(this.predIdx(), self.external.c.memory.get(this.pixBytes()));
        self.external.c.memory.leave(frame);
        1
    }

    fn LZWStream_getCode(&mut self, this: Ptr<LZWStream>) -> i32 {
        let mut c: i32 = 0;
        let mut code: i32 = 0;
        while self.external.c.memory.get(this.inputBits()) < self.external.c.memory.get(this.nextBits()) {
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if c == -1 {
                return -1;
            }
            self.external.c.memory.set(this.inputBuf(), self.external.c.memory.get(this.inputBuf()) << 8 | c & 255);
            self.external.c.memory.set(this.inputBits(), self.external.c.memory.get(this.inputBits()) + 8);
            self.external.c.memory.set(this.totalIn(), self.external.c.memory.get(this.totalIn()).wrapping_add(1));
        }
        code = self.external.c.memory.get(this.inputBuf()) >> self.external.c.memory.get(this.inputBits()) - self.external.c.memory.get(this.nextBits()) & (1_i32 << self.external.c.memory.get(this.nextBits())) - 1;
        self.external.c.memory.set(this.inputBits(), self.external.c.memory.get(this.inputBits()) - self.external.c.memory.get(this.nextBits()));
        code
    }

    pub(crate) fn StreamPredictor_drop(&mut self, this: Ptr<StreamPredictor>) {
        self.gfree(self.external.c.memory.get(this.predLine()).cast::<Void>());
    }

    fn StreamPredictor_new(&mut self, strA: Ptr<Stream>, predictorA: i32, widthA: i32, nCompsA: i32, nBitsA: i32) -> Ptr<StreamPredictor> {
        let made: Ptr<StreamPredictor> = self.external.c.memory.malloc(56).cast::<StreamPredictor>();
        self.StreamPredictor_init(made, strA, predictorA, widthA, nCompsA, nBitsA);
        made
    }

    fn CCITTFaxStream_getTwoDimCode(&mut self, this: Ptr<CCITTFaxStream>) -> i16 {
        let mut code: i32 = 0;
        let mut p: Ptr<CCITTCode> = Ptr::null();
        let mut n: i32 = 0;
        code = 0;
        if self.external.c.memory.get(this.endOfBlock()) != 0 {
            code = self.CCITTFaxStream_lookBits(this, 7) as i32;
            if code != -1 {
                p = self.external.c.Stream_twoDimTab1.at(code);
                if self.external.c.memory.get(p.bits()) as i32 > 0 {
                    self.CCITTFaxStream_eatBits(this, self.external.c.memory.get(p.bits()) as i32);
                    return self.external.c.memory.get(p.n());
                }
            }
        } else {
            n = 1;
            'repeat: while n <= 7 {
                code = self.CCITTFaxStream_lookBits(this, n) as i32;
                if code == -1 {
                    break 'repeat;
                }
                if n < 7 {
                    code <<= 7 - n;
                }
                p = self.external.c.Stream_twoDimTab1.at(code);
                if self.external.c.memory.get(p.bits()) as i32 == n {
                    self.CCITTFaxStream_eatBits(this, n);
                    return self.external.c.memory.get(p.n());
                }
                n += 1;
            }
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Bad two dim code ({0:04x}) in CCITTFax stream"), &[code.into()]);
        self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
        -1
    }

    fn CCITTFaxStream_addPixels(&mut self, this: Ptr<CCITTFaxStream>, mut a1: i32, blackPixels: i32) {
        if a1 > self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) {
            if a1 > self.external.c.memory.get(this.columns()) {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"CCITTFax row is wrong length ({0:d})"), &[a1.into()]);
                self.external.c.memory.set(this.err(), 1);
                self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
                a1 = self.external.c.memory.get(this.columns());
            }
            if self.external.c.memory.get(this.a0i()) & 1 ^ blackPixels != 0 {
                self.external.c.memory.set(this.a0i(), self.external.c.memory.get(this.a0i()) + 1);
            }
            self.external.c.memory.set(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i())), a1);
        }
    }

    fn CCITTFaxStream_getBlackCode(&mut self, this: Ptr<CCITTFaxStream>) -> i16 {
        let mut code: i16 = 0;
        let mut p: Ptr<CCITTCode> = Ptr::null();
        let mut n: i32 = 0;
        code = 0;
        if self.external.c.memory.get(this.endOfBlock()) != 0 {
            code = self.CCITTFaxStream_lookBits(this, 13);
            if code as i32 == -1 {
                return 1;
            }
            if code as i32 >> 7 == 0 {
                p = self.external.c.Stream_blackTab1.at(code);
            } else if code as i32 >> 9 == 0 && code as i32 >> 7 != 0 {
                p = self.external.c.Stream_blackTab2.at((code as i32 >> 1) - 64);
            } else {
                p = self.external.c.Stream_blackTab3.at(code as i32 >> 7);
            }
            if self.external.c.memory.get(p.bits()) as i32 > 0 {
                self.CCITTFaxStream_eatBits(this, self.external.c.memory.get(p.bits()) as i32);
                return self.external.c.memory.get(p.n());
            }
        } else {
            n = 2;
            while n <= 6 {
                code = self.CCITTFaxStream_lookBits(this, n);
                if code as i32 == -1 {
                    return 1;
                }
                if n < 6 {
                    code = ((code as i32) << 6 - n) as i16;
                }
                p = self.external.c.Stream_blackTab3.at(code);
                if self.external.c.memory.get(p.bits()) as i32 == n {
                    self.CCITTFaxStream_eatBits(this, n);
                    return self.external.c.memory.get(p.n());
                }
                n += 1;
            }
            n = 7;
            while n <= 12 {
                code = self.CCITTFaxStream_lookBits(this, n);
                if code as i32 == -1 {
                    return 1;
                }
                if n < 12 {
                    code = ((code as i32) << 12 - n) as i16;
                }
                if code as i32 >= 64 {
                    p = self.external.c.Stream_blackTab2.at(code as i32 - 64);
                    if self.external.c.memory.get(p.bits()) as i32 == n {
                        self.CCITTFaxStream_eatBits(this, n);
                        return self.external.c.memory.get(p.n());
                    }
                }
                n += 1;
            }
            n = 10;
            while n <= 13 {
                code = self.CCITTFaxStream_lookBits(this, n);
                if code as i32 == -1 {
                    return 1;
                }
                if n < 13 {
                    code = ((code as i32) << 13 - n) as i16;
                }
                p = self.external.c.Stream_blackTab1.at(code);
                if self.external.c.memory.get(p.bits()) as i32 == n {
                    self.CCITTFaxStream_eatBits(this, n);
                    return self.external.c.memory.get(p.n());
                }
                n += 1;
            }
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Bad black code ({0:04x}) in CCITTFax stream"), &[(code as i32).into()]);
        self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
        self.CCITTFaxStream_eatBits(this, 1);
        1
    }

    fn CCITTFaxStream_getWhiteCode(&mut self, this: Ptr<CCITTFaxStream>) -> i16 {
        let mut code: i16 = 0;
        let mut p: Ptr<CCITTCode> = Ptr::null();
        let mut n: i32 = 0;
        code = 0;
        if self.external.c.memory.get(this.endOfBlock()) != 0 {
            code = self.CCITTFaxStream_lookBits(this, 12);
            if code as i32 == -1 {
                return 1;
            }
            if code as i32 >> 5 == 0 {
                p = self.external.c.Stream_whiteTab1.at(code);
            } else {
                p = self.external.c.Stream_whiteTab2.at(code as i32 >> 3);
            }
            if self.external.c.memory.get(p.bits()) as i32 > 0 {
                self.CCITTFaxStream_eatBits(this, self.external.c.memory.get(p.bits()) as i32);
                return self.external.c.memory.get(p.n());
            }
        } else {
            n = 1;
            while n <= 9 {
                code = self.CCITTFaxStream_lookBits(this, n);
                if code as i32 == -1 {
                    return 1;
                }
                if n < 9 {
                    code = ((code as i32) << 9 - n) as i16;
                }
                p = self.external.c.Stream_whiteTab2.at(code);
                if self.external.c.memory.get(p.bits()) as i32 == n {
                    self.CCITTFaxStream_eatBits(this, n);
                    return self.external.c.memory.get(p.n());
                }
                n += 1;
            }
            n = 11;
            while n <= 12 {
                code = self.CCITTFaxStream_lookBits(this, n);
                if code as i32 == -1 {
                    return 1;
                }
                if n < 12 {
                    code = ((code as i32) << 12 - n) as i16;
                }
                p = self.external.c.Stream_whiteTab1.at(code);
                if self.external.c.memory.get(p.bits()) as i32 == n {
                    self.CCITTFaxStream_eatBits(this, n);
                    return self.external.c.memory.get(p.n());
                }
                n += 1;
            }
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Bad white code ({0:04x}) in CCITTFax stream"), &[(code as i32).into()]);
        self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
        self.CCITTFaxStream_eatBits(this, 1);
        1
    }

    fn CCITTFaxStream_addPixelsNeg(&mut self, this: Ptr<CCITTFaxStream>, mut a1: i32, blackPixels: i32) {
        if a1 > self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) {
            if a1 > self.external.c.memory.get(this.columns()) {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"CCITTFax row is wrong length ({0:d})"), &[a1.into()]);
                self.external.c.memory.set(this.err(), 1);
                self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
                a1 = self.external.c.memory.get(this.columns());
            }
            if self.external.c.memory.get(this.a0i()) & 1 ^ blackPixels != 0 {
                self.external.c.memory.set(this.a0i(), self.external.c.memory.get(this.a0i()) + 1);
            }
            self.external.c.memory.set(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i())), a1);
        } else if a1 < self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()))) {
            if a1 < 0 {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Invalid CCITTFax code"), &[]);
                self.external.c.memory.set(this.err(), 1);
                self.external.c.memory.set(this.nErrors(), self.external.c.memory.get(this.nErrors()) + 1);
                a1 = 0;
            }
            while self.external.c.memory.get(this.a0i()) > 0 && a1 <= self.external.c.memory.get(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i()) - 1)) {
                self.external.c.memory.set(this.a0i(), self.external.c.memory.get(this.a0i()) - 1);
            }
            self.external.c.memory.set(self.external.c.memory.get(this.codingLine()).at(self.external.c.memory.get(this.a0i())), a1);
        }
    }

    fn DCTStream_readMarker(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut c: i32 = 0;
        loop {
            loop {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if !(c != 255 && c != -1) {
                    break;
                }
            }
            loop {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c != 255 {
                    break;
                }
            }
            if c != 0 {
                break;
            }
        }
        c
    }

    fn DCTStream_readBaselineSOF(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut prec: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        self.DCTStream_read16(this);
        prec = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        let value = self.DCTStream_read16(this);
        self.external.c.memory.set(this.height(), value);
        let value_2 = self.DCTStream_read16(this);
        self.external.c.memory.set(this.width(), value_2);
        let value_3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.numComps(), value_3);
        if self.external.c.memory.get(this.numComps()) <= 0 || self.external.c.memory.get(this.numComps()) > 4 {
            let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_4, c!(b"Bad number of components in DCT stream"), &[]);
            self.external.c.memory.set(this.numComps(), 0);
            return 0;
        }
        if prec != 8 {
            let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_5, c!(b"Bad DCT precision {0:d}"), &[prec.into()]);
            return 0;
        }
        i = 0;
        while i < self.external.c.memory.get(this.numComps()) {
            let value_6 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.compInfo().at(i).id(), value_6);
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.compInfo().at(i).hSample(), c >> 4 & 15);
            self.external.c.memory.set(this.compInfo().at(i).vSample(), c & 15);
            let value_7 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.compInfo().at(i).quantTable(), value_7);
            if !(self.external.c.memory.get(this.compInfo().at(i).hSample()) == 1 || self.external.c.memory.get(this.compInfo().at(i).hSample()) == 2 || self.external.c.memory.get(this.compInfo().at(i).hSample()) == 4) || !(self.external.c.memory.get(this.compInfo().at(i).vSample()) == 1 || self.external.c.memory.get(this.compInfo().at(i).vSample()) == 2 || self.external.c.memory.get(this.compInfo().at(i).vSample()) == 4) {
                let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_8, c!(b"Bad DCT sampling factor"), &[]);
                return 0;
            }
            if self.external.c.memory.get(this.compInfo().at(i).quantTable()) < 0 || self.external.c.memory.get(this.compInfo().at(i).quantTable()) > 3 {
                let value_9 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_9, c!(b"Bad DCT quant table selector"), &[]);
                return 0;
            }
            i += 1;
        }
        self.external.c.memory.set(this.progressive(), 0);
        1
    }

    fn DCTStream_readProgressiveSOF(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut prec: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        self.DCTStream_read16(this);
        prec = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        let value = self.DCTStream_read16(this);
        self.external.c.memory.set(this.height(), value);
        let value_2 = self.DCTStream_read16(this);
        self.external.c.memory.set(this.width(), value_2);
        let value_3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.numComps(), value_3);
        if self.external.c.memory.get(this.numComps()) <= 0 || self.external.c.memory.get(this.numComps()) > 4 {
            let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_4, c!(b"Bad number of components in DCT stream"), &[]);
            self.external.c.memory.set(this.numComps(), 0);
            return 0;
        }
        if prec != 8 {
            let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_5, c!(b"Bad DCT precision {0:d}"), &[prec.into()]);
            return 0;
        }
        i = 0;
        while i < self.external.c.memory.get(this.numComps()) {
            let value_6 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.compInfo().at(i).id(), value_6);
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.compInfo().at(i).hSample(), c >> 4 & 15);
            self.external.c.memory.set(this.compInfo().at(i).vSample(), c & 15);
            let value_7 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.compInfo().at(i).quantTable(), value_7);
            if !(self.external.c.memory.get(this.compInfo().at(i).hSample()) == 1 || self.external.c.memory.get(this.compInfo().at(i).hSample()) == 2 || self.external.c.memory.get(this.compInfo().at(i).hSample()) == 4) || !(self.external.c.memory.get(this.compInfo().at(i).vSample()) == 1 || self.external.c.memory.get(this.compInfo().at(i).vSample()) == 2 || self.external.c.memory.get(this.compInfo().at(i).vSample()) == 4) {
                let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_8, c!(b"Bad DCT sampling factor"), &[]);
                return 0;
            }
            if self.external.c.memory.get(this.compInfo().at(i).quantTable()) < 0 || self.external.c.memory.get(this.compInfo().at(i).quantTable()) > 3 {
                let value_9 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_9, c!(b"Bad DCT quant table selector"), &[]);
                return 0;
            }
            i += 1;
        }
        self.external.c.memory.set(this.progressive(), 1);
        1
    }

    fn DCTStream_readHuffmanTables(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut tbl: Ptr<DCTHuffTable> = Ptr::null();
        let mut length: i32 = 0;
        let mut index: i32 = 0;
        let mut code: u16 = 0;
        let mut sym: u8 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        length = self.DCTStream_read16(this) - 2;
        while length > 0 {
            index = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            length -= 1;
            if index & 15 >= 4 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad DCT Huffman table"), &[]);
                return 0;
            }
            if index & 16 != 0 {
                index &= 15;
                if index >= self.external.c.memory.get(this.numACHuffTables()) {
                    self.external.c.memory.set(this.numACHuffTables(), index + 1);
                }
                tbl = this.acHuffTables().at(index);
            } else {
                index &= 15;
                if index >= self.external.c.memory.get(this.numDCHuffTables()) {
                    self.external.c.memory.set(this.numDCHuffTables(), index + 1);
                }
                tbl = this.dcHuffTables().at(index);
            }
            sym = 0;
            code = 0;
            i = 1;
            while i <= 16 {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                self.external.c.memory.set(tbl.firstSym().at(i), sym);
                self.external.c.memory.set(tbl.firstCode().at(i), code);
                self.external.c.memory.set(tbl.numCodes().at(i), c as u16);
                sym = (sym as i32 + c) as u8;
                code = (code as i32 + c << 1) as u16;
                i += 1;
            }
            length -= 16;
            i = 0;
            while i < sym as i32 {
                let value_2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) as u8;
                self.external.c.memory.set(tbl.sym().at(i), value_2);
                i += 1;
            }
            length -= sym as i32;
        }
        1
    }

    fn DCTStream_readScanInfo(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut length: i32 = 0;
        let mut id: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        length = self.DCTStream_read16(this) - 2;
        let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.scanInfo().numComps(), value);
        if self.external.c.memory.get(this.scanInfo().numComps()) <= 0 || self.external.c.memory.get(this.scanInfo().numComps()) > 4 {
            let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_2, c!(b"Bad number of components in DCT stream"), &[]);
            self.external.c.memory.set(this.scanInfo().numComps(), 0);
            return 0;
        }
        length -= 1;
        if length != 2 * self.external.c.memory.get(this.scanInfo().numComps()) + 3 {
            let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_3, c!(b"Bad DCT scan info block"), &[]);
            return 0;
        }
        j = 0;
        while j < self.external.c.memory.get(this.numComps()) {
            self.external.c.memory.set(this.scanInfo().comp().at(j), 0);
            j += 1;
        }
        i = 0;
        while i < self.external.c.memory.get(this.scanInfo().numComps()) {
            id = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if id == self.external.c.memory.get(this.compInfo().at(i).id()) {
                j = i;
            } else {
                j = 0;
                'repeat: while j < self.external.c.memory.get(this.numComps()) {
                    if id == self.external.c.memory.get(this.compInfo().at(j).id()) {
                        break 'repeat;
                    }
                    j += 1;
                }
                if j == self.external.c.memory.get(this.numComps()) {
                    let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_4, c!(b"Bad DCT component ID in scan info block"), &[]);
                    return 0;
                }
            }
            if self.external.c.memory.get(this.scanInfo().comp().at(j)) != 0 {
                let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_5, c!(b"Invalid DCT component ID in scan info block"), &[]);
                return 0;
            }
            self.external.c.memory.set(this.scanInfo().comp().at(j), 1);
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(this.scanInfo().dcHuffTable().at(j), c >> 4 & 15);
            self.external.c.memory.set(this.scanInfo().acHuffTable().at(j), c & 15);
            i += 1;
        }
        let value_6 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.scanInfo().firstCoeff(), value_6);
        let value_7 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.scanInfo().lastCoeff(), value_7);
        if self.external.c.memory.get(this.scanInfo().firstCoeff()) < 0 || self.external.c.memory.get(this.scanInfo().lastCoeff()) > 63 || self.external.c.memory.get(this.scanInfo().firstCoeff()) > self.external.c.memory.get(this.scanInfo().lastCoeff()) {
            let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_8, c!(b"Bad DCT coefficient numbers in scan info block"), &[]);
            return 0;
        }
        c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(this.scanInfo().ah(), c >> 4 & 15);
        self.external.c.memory.set(this.scanInfo().al(), c & 15);
        1
    }

    fn DCTStream_readQuantTables(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut length: i32 = 0;
        let mut prec: i32 = 0;
        let mut i: i32 = 0;
        let mut index: i32 = 0;
        length = self.DCTStream_read16(this) - 2;
        while length > 0 {
            index = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            prec = index >> 4 & 15;
            index &= 15;
            if prec > 1 || index >= 4 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad DCT quantization table"), &[]);
                return 0;
            }
            if index >= self.external.c.memory.get(this.numQuantTables()) {
                self.external.c.memory.set(this.numQuantTables(), index + 1);
            }
            i = 0;
            while i < 64 {
                if prec != 0 {
                    let value_2 = self.DCTStream_read16(this) as u16;
                    self.external.c.memory.set(this.quantTables().at(index).elements().at(self.external.c.memory.get(self.external.c.dctZigZag.at(i))), value_2);
                } else {
                    let value_3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) as u16;
                    self.external.c.memory.set(this.quantTables().at(index).elements().at(self.external.c.memory.get(self.external.c.dctZigZag.at(i))), value_3);
                }
                i += 1;
            }
            if prec != 0 {
                length -= 129;
            } else {
                length -= 65;
            }
        }
        1
    }

    fn DCTStream_readRestartInterval(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut length: i32 = 0;
        length = self.DCTStream_read16(this);
        if length != 4 {
            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value, c!(b"Bad DCT restart interval"), &[]);
            return 0;
        }
        let value_2 = self.DCTStream_read16(this);
        self.external.c.memory.set(this.restartInterval(), value_2);
        1
    }

    fn DCTStream_readJFIFMarker(&mut self, this: Ptr<DCTStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(5);
        let mut length: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        length = self.DCTStream_read16(this);
        length -= 2;
        if length >= 5 {
            i = 0;
            while i < 5 {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c == -1 {
                    let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value, c!(b"Bad DCT APP0 marker"), &[]);
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                self.external.c.memory.set(buf.at(i), c as i8);
                i += 1;
            }
            length -= 5;
            if self.external.c.memory.memcmp(buf.cast::<Void>(), c!(b"JFIF\0").cast::<Void>(), 5) == 0 {
                self.external.c.memory.set(this.gotJFIFMarker(), 1);
            }
        }
        while length > 0 {
            if self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) == -1 {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad DCT APP0 marker"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            length -= 1;
        }
        self.external.c.memory.leave(frame);
        1
    }

    fn DCTStream_readAdobeMarker(&mut self, this: Ptr<DCTStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(12);
        let mut length: i32 = 0;
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        length = self.DCTStream_read16(this);
        'err: {
            if length < 14 {
                break 'err;
            }
            i = 0;
            while i < 12 {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c == -1 {
                    break 'err;
                }
                self.external.c.memory.set(buf.at(i), c as i8);
                i += 1;
            }
            if self.external.c.memory.strncmp(buf, c!(b"Adobe"), 5) == 0 {
                self.external.c.memory.set(this.colorXform(), self.external.c.memory.get(buf.at(11)) as i32);
                self.external.c.memory.set(this.gotAdobeMarker(), 1);
            }
            i = 14;
            while i < length {
                if self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) == -1 {
                    break 'err;
                }
                i += 1;
            }
            self.external.c.memory.leave(frame);
            return 1;
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Bad DCT Adobe APP14 marker"), &[]);
        self.external.c.memory.leave(frame);
        0
    }

    fn DCTStream_read16(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        if c1 == -1 {
            return -1;
        }
        c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        if c2 == -1 {
            return -1;
        }
        (c1 << 8) + c2
    }

    fn DCTStream_restart(&mut self, this: Ptr<DCTStream>) {
        let mut i: i32 = 0;
        self.external.c.memory.set(this.inputBits(), 0);
        self.external.c.memory.set(this.restartCtr(), self.external.c.memory.get(this.restartInterval()));
        i = 0;
        while i < self.external.c.memory.get(this.numComps()) {
            self.external.c.memory.set(this.compInfo().at(i).prevDC(), 0);
            i += 1;
        }
        self.external.c.memory.set(this.eobRun(), 0);
    }

    fn DCTStream_readScan(&mut self, this: Ptr<DCTStream>) {
        let frame = self.external.c.memory.enter();
        let data = self.external.c.memory.local::<i32>(64);
        let mut x1: i32 = 0;
        let mut y1: i32 = 0;
        let mut dx1: i32 = 0;
        let mut dy1: i32 = 0;
        let mut x2: i32 = 0;
        let mut y2: i32 = 0;
        let mut y3: i32 = 0;
        let mut cc: i32 = 0;
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        let mut v: i32 = 0;
        let mut horiz: i32 = 0;
        let mut vert: i32 = 0;
        let mut vSub: i32 = 0;
        let mut p1: Ptr<i32> = Ptr::null();
        let mut c: i32 = 0;
        cc = 0;
        while cc < self.external.c.memory.get(this.numComps()) {
            if self.external.c.memory.get(this.scanInfo().comp().at(cc)) != 0 && (self.external.c.memory.get(this.scanInfo().dcHuffTable().at(cc)) >= self.external.c.memory.get(this.numDCHuffTables()) || (self.external.c.memory.get(this.progressive()) == 0 || self.external.c.memory.get(this.scanInfo().lastCoeff()) > 0) && self.external.c.memory.get(this.scanInfo().acHuffTable().at(cc)) >= self.external.c.memory.get(this.numACHuffTables())) {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad DCT data: invalid Huffman table index"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(this.compInfo().at(cc).quantTable()) > self.external.c.memory.get(this.numQuantTables()) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad DCT data: invalid quant table index"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            cc += 1;
        }
        if self.external.c.memory.get(this.scanInfo().numComps()) == 1 {
            cc = 0;
            'repeat: while cc < self.external.c.memory.get(this.numComps()) {
                if self.external.c.memory.get(this.scanInfo().comp().at(cc)) != 0 {
                    break 'repeat;
                }
                cc += 1;
            }
            dx1 = self.external.c.memory.get(this.mcuWidth()) / self.external.c.memory.get(this.compInfo().at(cc).hSample());
            dy1 = self.external.c.memory.get(this.mcuHeight()) / self.external.c.memory.get(this.compInfo().at(cc).vSample());
        } else {
            dx1 = self.external.c.memory.get(this.mcuWidth());
            dy1 = self.external.c.memory.get(this.mcuHeight());
        }
        y1 = 0;
        while y1 < self.external.c.memory.get(this.height()) {
            x1 = 0;
            while x1 < self.external.c.memory.get(this.width()) {
                if self.external.c.memory.get(this.restartInterval()) > 0 && self.external.c.memory.get(this.restartCtr()) == 0 {
                    c = self.DCTStream_readMarker(this);
                    if c != self.external.c.memory.get(this.restartMarker()) {
                        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_3, c!(b"Bad DCT data: incorrect restart marker"), &[]);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                    self.external.c.memory.set(this.restartMarker(), self.external.c.memory.get(this.restartMarker()) + 1);
                    if self.external.c.memory.get(this.restartMarker()) == 216 {
                        self.external.c.memory.set(this.restartMarker(), 208);
                    }
                    self.DCTStream_restart(this);
                }
                cc = 0;
                while cc < self.external.c.memory.get(this.numComps()) {
                    'step: {
                        if self.external.c.memory.get(this.scanInfo().comp().at(cc)) == 0 {
                            break 'step;
                        }
                        h = self.external.c.memory.get(this.compInfo().at(cc).hSample());
                        v = self.external.c.memory.get(this.compInfo().at(cc).vSample());
                        horiz = self.external.c.memory.get(this.mcuWidth()) / h;
                        vert = self.external.c.memory.get(this.mcuHeight()) / v;
                        vSub = vert / 8;
                        y2 = 0;
                        while y2 < dy1 {
                            x2 = 0;
                            while x2 < dx1 {
                                p1 = self.external.c.memory.get(this.frameBuf().at(cc)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + (x1 + x2));
                                y3 = 0;
                                i = 0;
                                while y3 < 8 {
                                    self.external.c.memory.set(data.at(i), self.external.c.memory.get(p1));
                                    self.external.c.memory.set(data.at(i + 1), self.external.c.memory.get(p1.at(1)));
                                    self.external.c.memory.set(data.at(i + 2), self.external.c.memory.get(p1.at(2)));
                                    self.external.c.memory.set(data.at(i + 3), self.external.c.memory.get(p1.at(3)));
                                    self.external.c.memory.set(data.at(i + 4), self.external.c.memory.get(p1.at(4)));
                                    self.external.c.memory.set(data.at(i + 5), self.external.c.memory.get(p1.at(5)));
                                    self.external.c.memory.set(data.at(i + 6), self.external.c.memory.get(p1.at(6)));
                                    self.external.c.memory.set(data.at(i + 7), self.external.c.memory.get(p1.at(7)));
                                    p1 = p1.at(self.external.c.memory.get(this.bufWidth()) * vSub);
                                    y3 += 1;
                                    i += 8;
                                }
                                if self.external.c.memory.get(this.progressive()) != 0 {
                                    if self.DCTStream_readProgressiveDataUnit(this, this.dcHuffTables().at(self.external.c.memory.get(this.scanInfo().dcHuffTable().at(cc))), this.acHuffTables().at(self.external.c.memory.get(this.scanInfo().acHuffTable().at(cc))), this.compInfo().at(cc).prevDC(), data) == 0 {
                                        self.external.c.memory.leave(frame);
                                        return;
                                    }
                                } else if self.DCTStream_readDataUnit(this, this.dcHuffTables().at(self.external.c.memory.get(this.scanInfo().dcHuffTable().at(cc))), this.acHuffTables().at(self.external.c.memory.get(this.scanInfo().acHuffTable().at(cc))), this.compInfo().at(cc).prevDC(), data) == 0 {
                                    self.external.c.memory.leave(frame);
                                    return;
                                }
                                p1 = self.external.c.memory.get(this.frameBuf().at(cc)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + (x1 + x2));
                                y3 = 0;
                                i = 0;
                                while y3 < 8 {
                                    self.external.c.memory.set(p1, self.external.c.memory.get(data.at(i)));
                                    self.external.c.memory.set(p1.at(1), self.external.c.memory.get(data.at(i + 1)));
                                    self.external.c.memory.set(p1.at(2), self.external.c.memory.get(data.at(i + 2)));
                                    self.external.c.memory.set(p1.at(3), self.external.c.memory.get(data.at(i + 3)));
                                    self.external.c.memory.set(p1.at(4), self.external.c.memory.get(data.at(i + 4)));
                                    self.external.c.memory.set(p1.at(5), self.external.c.memory.get(data.at(i + 5)));
                                    self.external.c.memory.set(p1.at(6), self.external.c.memory.get(data.at(i + 6)));
                                    self.external.c.memory.set(p1.at(7), self.external.c.memory.get(data.at(i + 7)));
                                    p1 = p1.at(self.external.c.memory.get(this.bufWidth()) * vSub);
                                    y3 += 1;
                                    i += 8;
                                }
                                x2 += horiz;
                            }
                            y2 += vert;
                        }
                    }
                    cc += 1;
                }
                self.external.c.memory.set(this.restartCtr(), self.external.c.memory.get(this.restartCtr()) - 1);
                x1 += dx1;
            }
            y1 += dy1;
        }
        self.external.c.memory.leave(frame);
    }

    fn DCTStream_decodeImage(&mut self, this: Ptr<DCTStream>) {
        let frame = self.external.c.memory.enter();
        let dataIn = self.external.c.memory.local::<i32>(64);
        let dataOut = self.external.c.memory.local::<u8>(64);
        let mut quantTable: Ptr<u16> = Ptr::null();
        let mut pY: i32 = 0;
        let mut pCb: i32 = 0;
        let mut pCr: i32 = 0;
        let mut pR: i32 = 0;
        let mut pG: i32 = 0;
        let mut pB: i32 = 0;
        let mut x1: i32 = 0;
        let mut y1: i32 = 0;
        let mut x2: i32 = 0;
        let mut y2: i32 = 0;
        let mut x3: i32 = 0;
        let mut y3: i32 = 0;
        let mut x4: i32 = 0;
        let mut y4: i32 = 0;
        let mut x5: i32 = 0;
        let mut y5: i32 = 0;
        let mut cc: i32 = 0;
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        let mut v: i32 = 0;
        let mut horiz: i32 = 0;
        let mut vert: i32 = 0;
        let mut hSub: i32 = 0;
        let mut vSub: i32 = 0;
        let mut p0: Ptr<i32> = Ptr::null();
        let mut p1: Ptr<i32> = Ptr::null();
        let mut p2: Ptr<i32> = Ptr::null();
        y1 = 0;
        while y1 < self.external.c.memory.get(this.bufHeight()) {
            x1 = 0;
            while x1 < self.external.c.memory.get(this.bufWidth()) {
                cc = 0;
                while cc < self.external.c.memory.get(this.numComps()) {
                    quantTable = this.quantTables().at(self.external.c.memory.get(this.compInfo().at(cc).quantTable())).elements();
                    h = self.external.c.memory.get(this.compInfo().at(cc).hSample());
                    v = self.external.c.memory.get(this.compInfo().at(cc).vSample());
                    horiz = self.external.c.memory.get(this.mcuWidth()) / h;
                    vert = self.external.c.memory.get(this.mcuHeight()) / v;
                    hSub = horiz / 8;
                    vSub = vert / 8;
                    y2 = 0;
                    while y2 < self.external.c.memory.get(this.mcuHeight()) {
                        x2 = 0;
                        while x2 < self.external.c.memory.get(this.mcuWidth()) {
                            p1 = self.external.c.memory.get(this.frameBuf().at(cc)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + (x1 + x2));
                            y3 = 0;
                            i = 0;
                            while y3 < 8 {
                                self.external.c.memory.set(dataIn.at(i), self.external.c.memory.get(p1));
                                self.external.c.memory.set(dataIn.at(i + 1), self.external.c.memory.get(p1.at(1)));
                                self.external.c.memory.set(dataIn.at(i + 2), self.external.c.memory.get(p1.at(2)));
                                self.external.c.memory.set(dataIn.at(i + 3), self.external.c.memory.get(p1.at(3)));
                                self.external.c.memory.set(dataIn.at(i + 4), self.external.c.memory.get(p1.at(4)));
                                self.external.c.memory.set(dataIn.at(i + 5), self.external.c.memory.get(p1.at(5)));
                                self.external.c.memory.set(dataIn.at(i + 6), self.external.c.memory.get(p1.at(6)));
                                self.external.c.memory.set(dataIn.at(i + 7), self.external.c.memory.get(p1.at(7)));
                                p1 = p1.at(self.external.c.memory.get(this.bufWidth()) * vSub);
                                y3 += 1;
                                i += 8;
                            }
                            self.DCTStream_transformDataUnit(this, quantTable, dataIn, dataOut);
                            p1 = self.external.c.memory.get(this.frameBuf().at(cc)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + (x1 + x2));
                            if hSub == 1 && vSub == 1 {
                                y3 = 0;
                                i = 0;
                                while y3 < 8 {
                                    self.external.c.memory.set(p1, self.external.c.memory.get(dataOut.at(i)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(1), self.external.c.memory.get(dataOut.at(i + 1)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(2), self.external.c.memory.get(dataOut.at(i + 2)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(3), self.external.c.memory.get(dataOut.at(i + 3)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(4), self.external.c.memory.get(dataOut.at(i + 4)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(5), self.external.c.memory.get(dataOut.at(i + 5)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(6), self.external.c.memory.get(dataOut.at(i + 6)) as i32 & 255);
                                    self.external.c.memory.set(p1.at(7), self.external.c.memory.get(dataOut.at(i + 7)) as i32 & 255);
                                    p1 = p1.at(self.external.c.memory.get(this.bufWidth()));
                                    y3 += 1;
                                    i += 8;
                                }
                            } else if hSub == 2 && vSub == 2 {
                                p2 = p1.at(self.external.c.memory.get(this.bufWidth()));
                                y3 = 0;
                                i = 0;
                                while y3 < 16 {
                                    let value = self.external.c.memory.get(dataOut.at(i)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(1), value);
                                    let value_2 = value;
                                    self.external.c.memory.set(p2, value_2);
                                    let value_3 = value_2;
                                    self.external.c.memory.set(p1.at(1), value_3);
                                    self.external.c.memory.set(p1, value_3);
                                    let value_4 = self.external.c.memory.get(dataOut.at(i + 1)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(3), value_4);
                                    let value_5 = value_4;
                                    self.external.c.memory.set(p2.at(2), value_5);
                                    let value_6 = value_5;
                                    self.external.c.memory.set(p1.at(3), value_6);
                                    self.external.c.memory.set(p1.at(2), value_6);
                                    let value_7 = self.external.c.memory.get(dataOut.at(i + 2)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(5), value_7);
                                    let value_8 = value_7;
                                    self.external.c.memory.set(p2.at(4), value_8);
                                    let value_9 = value_8;
                                    self.external.c.memory.set(p1.at(5), value_9);
                                    self.external.c.memory.set(p1.at(4), value_9);
                                    let value_10 = self.external.c.memory.get(dataOut.at(i + 3)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(7), value_10);
                                    let value_11 = value_10;
                                    self.external.c.memory.set(p2.at(6), value_11);
                                    let value_12 = value_11;
                                    self.external.c.memory.set(p1.at(7), value_12);
                                    self.external.c.memory.set(p1.at(6), value_12);
                                    let value_13 = self.external.c.memory.get(dataOut.at(i + 4)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(9), value_13);
                                    let value_14 = value_13;
                                    self.external.c.memory.set(p2.at(8), value_14);
                                    let value_15 = value_14;
                                    self.external.c.memory.set(p1.at(9), value_15);
                                    self.external.c.memory.set(p1.at(8), value_15);
                                    let value_16 = self.external.c.memory.get(dataOut.at(i + 5)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(11), value_16);
                                    let value_17 = value_16;
                                    self.external.c.memory.set(p2.at(10), value_17);
                                    let value_18 = value_17;
                                    self.external.c.memory.set(p1.at(11), value_18);
                                    self.external.c.memory.set(p1.at(10), value_18);
                                    let value_19 = self.external.c.memory.get(dataOut.at(i + 6)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(13), value_19);
                                    let value_20 = value_19;
                                    self.external.c.memory.set(p2.at(12), value_20);
                                    let value_21 = value_20;
                                    self.external.c.memory.set(p1.at(13), value_21);
                                    self.external.c.memory.set(p1.at(12), value_21);
                                    let value_22 = self.external.c.memory.get(dataOut.at(i + 7)) as i32 & 255;
                                    self.external.c.memory.set(p2.at(15), value_22);
                                    let value_23 = value_22;
                                    self.external.c.memory.set(p2.at(14), value_23);
                                    let value_24 = value_23;
                                    self.external.c.memory.set(p1.at(15), value_24);
                                    self.external.c.memory.set(p1.at(14), value_24);
                                    p1 = p1.at(self.external.c.memory.get(this.bufWidth()) * 2);
                                    p2 = p2.at(self.external.c.memory.get(this.bufWidth()) * 2);
                                    y3 += 2;
                                    i += 8;
                                }
                            } else {
                                i = 0;
                                y3 = 0;
                                y4 = 0;
                                while y3 < 8 {
                                    x3 = 0;
                                    x4 = 0;
                                    while x3 < 8 {
                                        p2 = p1.at(x4);
                                        y5 = 0;
                                        while y5 < vSub {
                                            x5 = 0;
                                            while x5 < hSub {
                                                self.external.c.memory.set(p2.at(x5), self.external.c.memory.get(dataOut.at(i)) as i32 & 255);
                                                x5 += 1;
                                            }
                                            p2 = p2.at(self.external.c.memory.get(this.bufWidth()));
                                            y5 += 1;
                                        }
                                        i += 1;
                                        x3 += 1;
                                        x4 += hSub;
                                    }
                                    p1 = p1.at(self.external.c.memory.get(this.bufWidth()) * vSub);
                                    y3 += 1;
                                    y4 += vSub;
                                }
                            }
                            x2 += horiz;
                        }
                        y2 += vert;
                    }
                    cc += 1;
                }
                if self.external.c.memory.get(this.colorXform()) != 0 {
                    if self.external.c.memory.get(this.numComps()) == 3 {
                        y2 = 0;
                        while y2 < self.external.c.memory.get(this.mcuHeight()) {
                            p0 = self.external.c.memory.get(this.frameBuf()).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + x1);
                            p1 = self.external.c.memory.get(this.frameBuf().at(1)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + x1);
                            p2 = self.external.c.memory.get(this.frameBuf().at(2)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + x1);
                            x2 = 0;
                            while x2 < self.external.c.memory.get(this.mcuWidth()) {
                                pY = self.external.c.memory.get(p0);
                                pCb = self.external.c.memory.get(p1) - 128;
                                pCr = self.external.c.memory.get(p2) - 128;
                                pR = (pY << 16) + 91881 * pCr + 32768 >> 16;
                                let old = p0;
                                p0 = old.at(1);
                                let value_25 = self.dctClip(pR) as i32;
                                self.external.c.memory.set(old, value_25);
                                pG = (pY << 16) + -22553 * pCb + -46802 * pCr + 32768 >> 16;
                                let old_2 = p1;
                                p1 = old_2.at(1);
                                let value_26 = self.dctClip(pG) as i32;
                                self.external.c.memory.set(old_2, value_26);
                                pB = (pY << 16) + 116130 * pCb + 32768 >> 16;
                                let old_3 = p2;
                                p2 = old_3.at(1);
                                let value_27 = self.dctClip(pB) as i32;
                                self.external.c.memory.set(old_3, value_27);
                                x2 += 1;
                            }
                            y2 += 1;
                        }
                    } else if self.external.c.memory.get(this.numComps()) == 4 {
                        y2 = 0;
                        while y2 < self.external.c.memory.get(this.mcuHeight()) {
                            p0 = self.external.c.memory.get(this.frameBuf()).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + x1);
                            p1 = self.external.c.memory.get(this.frameBuf().at(1)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + x1);
                            p2 = self.external.c.memory.get(this.frameBuf().at(2)).at((y1 + y2) * self.external.c.memory.get(this.bufWidth()) + x1);
                            x2 = 0;
                            while x2 < self.external.c.memory.get(this.mcuWidth()) {
                                pY = self.external.c.memory.get(p0);
                                pCb = self.external.c.memory.get(p1) - 128;
                                pCr = self.external.c.memory.get(p2) - 128;
                                pR = (pY << 16) + 91881 * pCr + 32768 >> 16;
                                let old_4 = p0;
                                p0 = old_4.at(1);
                                let value_28 = 255 - self.dctClip(pR) as i32;
                                self.external.c.memory.set(old_4, value_28);
                                pG = (pY << 16) + -22553 * pCb + -46802 * pCr + 32768 >> 16;
                                let old_5 = p1;
                                p1 = old_5.at(1);
                                let value_29 = 255 - self.dctClip(pG) as i32;
                                self.external.c.memory.set(old_5, value_29);
                                pB = (pY << 16) + 116130 * pCb + 32768 >> 16;
                                let old_6 = p2;
                                p2 = old_6.at(1);
                                let value_30 = 255 - self.dctClip(pB) as i32;
                                self.external.c.memory.set(old_6, value_30);
                                x2 += 1;
                            }
                            y2 += 1;
                        }
                    }
                }
                x1 += self.external.c.memory.get(this.mcuWidth());
            }
            y1 += self.external.c.memory.get(this.mcuHeight());
        }
        self.external.c.memory.leave(frame);
    }

    fn DCTStream_readDataUnit(&mut self, this: Ptr<DCTStream>, dcHuffTable: Ptr<DCTHuffTable>, acHuffTable: Ptr<DCTHuffTable>, prevDC: Ptr<i32>, data: Ptr<i32>) -> i32 {
        let mut run: i32 = 0;
        let mut size: i32 = 0;
        let mut amp: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        size = self.DCTStream_readHuffSym(this, dcHuffTable);
        if size == 9999 {
            return 0;
        }
        if size > 0 {
            amp = self.DCTStream_readAmp(this, size);
            if amp == 9999 {
                return 0;
            }
        } else {
            amp = 0;
        }
        let value = self.external.c.memory.get(prevDC) + amp;
        self.external.c.memory.set(prevDC, value);
        self.external.c.memory.set(data, value);
        i = 1;
        while i < 64 {
            self.external.c.memory.set(data.at(i), 0);
            i += 1;
        }
        i = 1;
        while i < 64 {
            run = 0;
            while {
                c = self.DCTStream_readHuffSym(this, acHuffTable);
                c == 240 && run < 48
            } {
                run += 16;
            }
            if c == 9999 {
                return 0;
            }
            if c == 0 {
                break;
            } else {
                run += c >> 4 & 15;
                size = c & 15;
                amp = self.DCTStream_readAmp(this, size);
                if amp == 9999 {
                    return 0;
                }
                i += run;
                if i < 64 {
                    let old = i;
                    i += 1;
                    j = self.external.c.memory.get(self.external.c.dctZigZag.at(old));
                    self.external.c.memory.set(data.at(j), amp);
                }
            }
        }
        1
    }

    fn DCTStream_transformDataUnit(&mut self, this: Ptr<DCTStream>, quantTable: Ptr<u16>, dataIn: Ptr<i32>, dataOut: Ptr<u8>) {
        let mut v0: i32 = 0;
        let mut v1: i32 = 0;
        let mut v2: i32 = 0;
        let mut v3: i32 = 0;
        let mut v4: i32 = 0;
        let mut v5: i32 = 0;
        let mut v6: i32 = 0;
        let mut v7: i32 = 0;
        let mut t0: i32 = 0;
        let mut t1: i32 = 0;
        let mut t2: i32 = 0;
        let mut t3: i32 = 0;
        let mut t4: i32 = 0;
        let mut t5: i32 = 0;
        let mut t6: i32 = 0;
        let mut t7: i32 = 0;
        let mut p: Ptr<i32> = Ptr::null();
        let mut scale: Ptr<i32> = Ptr::null();
        let mut q: Ptr<u16> = Ptr::null();
        let mut i: i32 = 0;
        i = 0;
        while i < 64 {
            'step: {
                p = dataIn.at(i);
                q = quantTable.at(i);
                scale = self.external.c.idctScaleMat.at(i);
                if self.external.c.memory.get(p.at(1)) == 0 && self.external.c.memory.get(p.at(2)) == 0 && self.external.c.memory.get(p.at(3)) == 0 && self.external.c.memory.get(p.at(4)) == 0 && self.external.c.memory.get(p.at(5)) == 0 && self.external.c.memory.get(p.at(6)) == 0 && self.external.c.memory.get(p.at(7)) == 0 {
                    t0 = self.external.c.memory.get(p) * self.external.c.memory.get(q) as i32 * self.external.c.memory.get(scale);
                    if i == 0 {
                        t0 += 4096;
                    }
                    self.external.c.memory.set(p, t0);
                    self.external.c.memory.set(p.at(1), t0);
                    self.external.c.memory.set(p.at(2), t0);
                    self.external.c.memory.set(p.at(3), t0);
                    self.external.c.memory.set(p.at(4), t0);
                    self.external.c.memory.set(p.at(5), t0);
                    self.external.c.memory.set(p.at(6), t0);
                    self.external.c.memory.set(p.at(7), t0);
                    break 'step;
                }
                v0 = self.external.c.memory.get(p) * self.external.c.memory.get(q) as i32 * self.external.c.memory.get(scale);
                if i == 0 {
                    v0 += 4096;
                }
                v1 = self.external.c.memory.get(p.at(4)) * self.external.c.memory.get(q.at(4)) as i32 * self.external.c.memory.get(scale.at(4));
                v2 = self.external.c.memory.get(p.at(2)) * self.external.c.memory.get(q.at(2)) as i32 * self.external.c.memory.get(scale.at(2));
                v3 = self.external.c.memory.get(p.at(6)) * self.external.c.memory.get(q.at(6)) as i32 * self.external.c.memory.get(scale.at(6));
                t0 = self.external.c.memory.get(p.at(1)) * self.external.c.memory.get(q.at(1)) as i32 * self.external.c.memory.get(scale.at(1));
                t1 = self.external.c.memory.get(p.at(7)) * self.external.c.memory.get(q.at(7)) as i32 * self.external.c.memory.get(scale.at(7));
                v4 = t0 - t1;
                v7 = t0 + t1;
                v5 = self.external.c.memory.get(p.at(3)) * self.external.c.memory.get(q.at(3)) as i32 * self.external.c.memory.get(scale.at(3));
                v6 = self.external.c.memory.get(p.at(5)) * self.external.c.memory.get(q.at(5)) as i32 * self.external.c.memory.get(scale.at(5));
                t0 = v0 - v1;
                v0 = v0 + v1;
                v1 = t0;
                t0 = v2 + (v2 >> 5);
                t1 = t0 >> 2;
                t2 = t1 + (v2 >> 4);
                t3 = t0 - t1;
                t4 = v3 + (v3 >> 5);
                t5 = t4 >> 2;
                t6 = t5 + (v3 >> 4);
                t7 = t4 - t5;
                v2 = t2 - t7;
                v3 = t3 + t6;
                t0 = v4 - v6;
                v4 = v4 + v6;
                v6 = t0;
                t0 = v7 + v5;
                v5 = v7 - v5;
                v7 = t0;
                t0 = v0 - v3;
                v0 = v0 + v3;
                v3 = t0;
                t0 = v1 - v2;
                v1 = v1 + v2;
                v2 = t0;
                t0 = (v4 >> 9) - v4;
                t1 = v4 >> 1;
                t2 = (t0 >> 2) - t0;
                t3 = (v7 >> 9) - v7;
                t4 = v7 >> 1;
                t5 = (t3 >> 2) - t3;
                v4 = t2 - t4;
                v7 = t1 + t5;
                t0 = (v5 >> 3) - (v5 >> 7);
                t1 = t0 - (v5 >> 11);
                t2 = t0 + (t1 >> 1);
                t3 = v5 - t0;
                t4 = (v6 >> 3) - (v6 >> 7);
                t5 = t4 - (v6 >> 11);
                t6 = t4 + (t5 >> 1);
                t7 = v6 - t4;
                v5 = t3 - t6;
                v6 = t2 + t7;
                self.external.c.memory.set(p, v0 + v7);
                self.external.c.memory.set(p.at(7), v0 - v7);
                self.external.c.memory.set(p.at(1), v1 + v6);
                self.external.c.memory.set(p.at(6), v1 - v6);
                self.external.c.memory.set(p.at(2), v2 + v5);
                self.external.c.memory.set(p.at(5), v2 - v5);
                self.external.c.memory.set(p.at(3), v3 + v4);
                self.external.c.memory.set(p.at(4), v3 - v4);
            }
            i += 8;
        }
        i = 0;
        while i < 8 {
            'step_2: {
                p = dataIn.at(i);
                if self.external.c.memory.get(p.at(8)) == 0 && self.external.c.memory.get(p.at(16)) == 0 && self.external.c.memory.get(p.at(24)) == 0 && self.external.c.memory.get(p.at(32)) == 0 && self.external.c.memory.get(p.at(40)) == 0 && self.external.c.memory.get(p.at(48)) == 0 && self.external.c.memory.get(p.at(56)) == 0 {
                    t0 = self.external.c.memory.get(p);
                    self.external.c.memory.set(p.at(8), t0);
                    self.external.c.memory.set(p.at(16), t0);
                    self.external.c.memory.set(p.at(24), t0);
                    self.external.c.memory.set(p.at(32), t0);
                    self.external.c.memory.set(p.at(40), t0);
                    self.external.c.memory.set(p.at(48), t0);
                    self.external.c.memory.set(p.at(56), t0);
                    break 'step_2;
                }
                v0 = self.external.c.memory.get(p);
                v1 = self.external.c.memory.get(p.at(32));
                v2 = self.external.c.memory.get(p.at(16));
                v3 = self.external.c.memory.get(p.at(48));
                t0 = self.external.c.memory.get(p.at(8));
                t1 = self.external.c.memory.get(p.at(56));
                v4 = t0 - t1;
                v7 = t0 + t1;
                v5 = self.external.c.memory.get(p.at(24));
                v6 = self.external.c.memory.get(p.at(40));
                t0 = v0 - v1;
                v0 = v0 + v1;
                v1 = t0;
                t0 = v2 + (v2 >> 5);
                t1 = t0 >> 2;
                t2 = t1 + (v2 >> 4);
                t3 = t0 - t1;
                t4 = v3 + (v3 >> 5);
                t5 = t4 >> 2;
                t6 = t5 + (v3 >> 4);
                t7 = t4 - t5;
                v2 = t2 - t7;
                v3 = t3 + t6;
                t0 = v4 - v6;
                v4 = v4 + v6;
                v6 = t0;
                t0 = v7 + v5;
                v5 = v7 - v5;
                v7 = t0;
                t0 = v0 - v3;
                v0 = v0 + v3;
                v3 = t0;
                t0 = v1 - v2;
                v1 = v1 + v2;
                v2 = t0;
                t0 = (v4 >> 9) - v4;
                t1 = v4 >> 1;
                t2 = (t0 >> 2) - t0;
                t3 = (v7 >> 9) - v7;
                t4 = v7 >> 1;
                t5 = (t3 >> 2) - t3;
                v4 = t2 - t4;
                v7 = t1 + t5;
                t0 = (v5 >> 3) - (v5 >> 7);
                t1 = t0 - (v5 >> 11);
                t2 = t0 + (t1 >> 1);
                t3 = v5 - t0;
                t4 = (v6 >> 3) - (v6 >> 7);
                t5 = t4 - (v6 >> 11);
                t6 = t4 + (t5 >> 1);
                t7 = v6 - t4;
                v5 = t3 - t6;
                v6 = t2 + t7;
                self.external.c.memory.set(p, v0 + v7);
                self.external.c.memory.set(p.at(56), v0 - v7);
                self.external.c.memory.set(p.at(8), v1 + v6);
                self.external.c.memory.set(p.at(48), v1 - v6);
                self.external.c.memory.set(p.at(16), v2 + v5);
                self.external.c.memory.set(p.at(40), v2 - v5);
                self.external.c.memory.set(p.at(24), v3 + v4);
                self.external.c.memory.set(p.at(32), v3 - v4);
            }
            i += 1;
        }
        i = 0;
        while i < 64 {
            let value = self.dctClip(128 + (self.external.c.memory.get(dataIn.at(i)) >> 13));
            self.external.c.memory.set(dataOut.at(i), value);
            i += 1;
        }
    }

    fn dctClip(&mut self, x: i32) -> u8 {
        self.external.c.memory.get(self.external.c.dctClipData.at(384 + x & 1023))
    }

    fn dctClipInit(&mut self) {
        let mut i: i32 = 0;
        if self.external.c.dctClipInit_initDone == 0 {
            i = -384;
            while i < 0 {
                self.external.c.memory.set(self.external.c.dctClipData.at(384 + i), 0);
                i += 1;
            }
            i = 0;
            while i < 256 {
                self.external.c.memory.set(self.external.c.dctClipData.at(384 + i), i as u8);
                i += 1;
            }
            i = 256;
            while i < 639 {
                self.external.c.memory.set(self.external.c.dctClipData.at(384 + i), 255);
                i += 1;
            }
            self.external.c.dctClipInit_initDone = 1;
        }
    }

    fn FlateStream_startBlock(&mut self, this: Ptr<FlateStream>) -> i32 {
        let mut blockHdr: i32 = 0;
        let mut c: i32 = 0;
        let mut check: i32 = 0;
        if self.external.c.memory.get(this.litCodeTab().codes()) != self.external.c.memory.get(self.external.c.FlateStream_fixedLitCodeTab.codes()) {
            self.gfree(self.external.c.memory.get(this.litCodeTab().codes()).cast::<Void>());
        }
        self.external.c.memory.set(this.litCodeTab().codes(), Ptr::null());
        if self.external.c.memory.get(this.distCodeTab().codes()) != self.external.c.memory.get(self.external.c.FlateStream_fixedDistCodeTab.codes()) {
            self.gfree(self.external.c.memory.get(this.distCodeTab().codes()).cast::<Void>());
        }
        self.external.c.memory.set(this.distCodeTab().codes(), Ptr::null());
        blockHdr = self.FlateStream_getCodeWord(this, 3);
        if blockHdr & 1 != 0 {
            self.external.c.memory.set(this.eof(), 1);
        }
        blockHdr >>= 1;
        'err: {
            if blockHdr == 0 {
                self.external.c.memory.set(this.compressedBlock(), 0);
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c == -1 {
                    break 'err;
                }
                self.external.c.memory.set(this.blockLen(), c & 255);
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c == -1 {
                    break 'err;
                }
                self.external.c.memory.set(this.blockLen(), self.external.c.memory.get(this.blockLen()) | (c & 255) << 8);
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c == -1 {
                    break 'err;
                }
                check = c & 255;
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                if c == -1 {
                    break 'err;
                }
                check |= (c & 255) << 8;
                if check != !self.external.c.memory.get(this.blockLen()) & 65535 {
                    break 'err;
                }
                self.external.c.memory.set(this.codeBuf(), 0);
                self.external.c.memory.set(this.codeSize(), 0);
                self.external.c.memory.set(this.totalIn(), self.external.c.memory.get(this.totalIn()).wrapping_add(4));
            } else if blockHdr == 1 {
                self.external.c.memory.set(this.compressedBlock(), 1);
                self.FlateStream_loadFixedCodes(this);
            } else if blockHdr == 2 {
                self.external.c.memory.set(this.compressedBlock(), 1);
                if self.FlateStream_readDynamicCodes(this) == 0 {
                    break 'err;
                }
            } else {
                break 'err;
            }
            self.external.c.memory.set(this.endOfBlock(), 0);
            return 1;
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Bad block header in flate stream"), &[]);
        self.external.c.memory.set(this.eof(), 1);
        self.external.c.memory.set(this.endOfBlock(), 1);
        0
    }

    fn FlateStream_getHuffmanCodeWord(&mut self, this: Ptr<FlateStream>, tab: Ptr<FlateHuffmanTab>) -> i32 {
        let mut code: Ptr<FlateCode> = Ptr::null();
        let mut c: i32 = 0;
        while self.external.c.memory.get(this.codeSize()) < self.external.c.memory.get(tab.maxLen()) {
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if c == -1 {
                break;
            }
            self.external.c.memory.set(this.codeBuf(), self.external.c.memory.get(this.codeBuf()) | (c & 255) << self.external.c.memory.get(this.codeSize()));
            self.external.c.memory.set(this.codeSize(), self.external.c.memory.get(this.codeSize()) + 8);
            self.external.c.memory.set(this.totalIn(), self.external.c.memory.get(this.totalIn()).wrapping_add(1));
        }
        code = self.external.c.memory.get(tab.codes()).at(self.external.c.memory.get(this.codeBuf()) & (1_i32 << self.external.c.memory.get(tab.maxLen())) - 1);
        if self.external.c.memory.get(this.codeSize()) == 0 || self.external.c.memory.get(this.codeSize()) < self.external.c.memory.get(code.len()) as i32 || self.external.c.memory.get(code.len()) as i32 == 0 {
            return -1;
        }
        self.external.c.memory.set(this.codeBuf(), self.external.c.memory.get(this.codeBuf()) >> self.external.c.memory.get(code.len()) as i32);
        self.external.c.memory.set(this.codeSize(), self.external.c.memory.get(this.codeSize()) - self.external.c.memory.get(code.len()) as i32);
        self.external.c.memory.get(code.val()) as i32
    }

    fn FlateStream_getCodeWord(&mut self, this: Ptr<FlateStream>, bits: i32) -> i32 {
        let mut c: i32 = 0;
        while self.external.c.memory.get(this.codeSize()) < bits {
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if c == -1 {
                return -1;
            }
            self.external.c.memory.set(this.codeBuf(), self.external.c.memory.get(this.codeBuf()) | (c & 255) << self.external.c.memory.get(this.codeSize()));
            self.external.c.memory.set(this.codeSize(), self.external.c.memory.get(this.codeSize()) + 8);
            self.external.c.memory.set(this.totalIn(), self.external.c.memory.get(this.totalIn()).wrapping_add(1));
        }
        c = self.external.c.memory.get(this.codeBuf()) & (1_i32 << bits) - 1;
        self.external.c.memory.set(this.codeBuf(), self.external.c.memory.get(this.codeBuf()) >> bits);
        self.external.c.memory.set(this.codeSize(), self.external.c.memory.get(this.codeSize()) - bits);
        c
    }

    pub(crate) fn BufStream_reset(&mut self, this: Ptr<BufStream>) {
        let mut i: i32 = 0;
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        i = 0;
        while i < self.external.c.memory.get(this.bufSize()) {
            let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            self.external.c.memory.set(self.external.c.memory.get(this.buf()).at(i), value);
            i += 1;
        }
    }

    pub(crate) fn BufStream_getChar(&mut self, this: Ptr<BufStream>) -> i32 {
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        c = self.external.c.memory.get(self.external.c.memory.get(this.buf()));
        i = 1;
        while i < self.external.c.memory.get(this.bufSize()) {
            self.external.c.memory.set(self.external.c.memory.get(this.buf()).at(i - 1), self.external.c.memory.get(self.external.c.memory.get(this.buf()).at(i)));
            i += 1;
        }
        let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.external.c.memory.set(self.external.c.memory.get(this.buf()).at(self.external.c.memory.get(this.bufSize()) - 1), value);
        c
    }

    pub(crate) fn BufStream_copy(&mut self, this: Ptr<BufStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.BufStream_new(value, self.external.c.memory.get(this.bufSize())).cast::<Stream>()
    }

    pub(crate) fn BufStream_drop(&mut self, this: Ptr<BufStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 15);
        self.gfree(self.external.c.memory.get(this.buf()).cast::<Void>());
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn BufStream_lookChar(&mut self, this: Ptr<BufStream>) -> i32 {
        self.external.c.memory.get(self.external.c.memory.get(this.buf()))
    }

    pub(crate) fn BufStream_new(&mut self, strA: Ptr<Stream>, bufSizeA: i32) -> Ptr<BufStream> {
        let made: Ptr<BufStream> = self.external.c.memory.malloc(32).cast::<BufStream>();
        self.BufStream_init(made, strA, bufSizeA);
        made
    }

    pub(crate) fn Stream_getRawChar(&mut self, this: Ptr<Stream>) -> i32 {
        self.c_error(7, -1, c!(b"Called getRawChar() on non-predictor stream"), &[]);
        -1
    }

    pub(crate) fn LZWStream_getRawChar(&mut self, this: Ptr<LZWStream>) -> i32 {
        if self.external.c.memory.get(this.eof()) != 0 {
            return -1;
        }
        if self.external.c.memory.get(this.seqIndex()) >= self.external.c.memory.get(this.seqLength()) {
            if self.LZWStream_processNextCode(this) == 0 {
                return -1;
            }
        }
        let old = self.external.c.memory.get(this.seqIndex());
        self.external.c.memory.set(this.seqIndex(), old + 1);
        self.external.c.memory.get(this.seqBuf().at(old)) as i32
    }

    pub(crate) fn FlateStream_getRawChar(&mut self, this: Ptr<FlateStream>) -> i32 {
        let mut c: i32 = 0;
        while self.external.c.memory.get(this.remain()) == 0 {
            if self.external.c.memory.get(this.endOfBlock()) != 0 && self.external.c.memory.get(this.eof()) != 0 {
                return -1;
            }
            self.FlateStream_readSome(this);
        }
        c = self.external.c.memory.get(this.buf().at(self.external.c.memory.get(this.index()))) as i32;
        self.external.c.memory.set(this.index(), self.external.c.memory.get(this.index()) + 1 & 32767);
        self.external.c.memory.set(this.remain(), self.external.c.memory.get(this.remain()) - 1);
        c
    }

    fn StreamPredictor_init(&mut self, this: Ptr<StreamPredictor>, strA: Ptr<Stream>, predictorA: i32, widthA: i32, nCompsA: i32, nBitsA: i32) {
        self.external.c.memory.set(this.str(), strA);
        self.external.c.memory.set(this.predictor(), predictorA);
        self.external.c.memory.set(this.width(), widthA);
        self.external.c.memory.set(this.nComps(), nCompsA);
        self.external.c.memory.set(this.nBits(), nBitsA);
        self.external.c.memory.set(this.predLine(), Ptr::null());
        self.external.c.memory.set(this.ok(), 0);
        self.external.c.memory.set(this.nVals(), self.external.c.memory.get(this.width()) * self.external.c.memory.get(this.nComps()));
        self.external.c.memory.set(this.pixBytes(), self.external.c.memory.get(this.nComps()) * self.external.c.memory.get(this.nBits()) + 7 >> 3);
        self.external.c.memory.set(this.rowBytes(), (self.external.c.memory.get(this.nVals()) * self.external.c.memory.get(this.nBits()) + 7 >> 3) + self.external.c.memory.get(this.pixBytes()));
        if self.external.c.memory.get(this.width()) <= 0 || self.external.c.memory.get(this.nComps()) <= 0 || self.external.c.memory.get(this.nBits()) <= 0 || self.external.c.memory.get(this.nComps()) > 32 || self.external.c.memory.get(this.nBits()) > 16 || self.external.c.memory.get(this.width()) >= 2147483647 / self.external.c.memory.get(this.nComps()) || self.external.c.memory.get(this.nVals()) >= 2147483640 / self.external.c.memory.get(this.nBits()) {
            return;
        }
        let value = self.gmalloc(self.external.c.memory.get(this.rowBytes())).cast::<u8>();
        self.external.c.memory.set(this.predLine(), value);
        self.StreamPredictor_reset(this);
        self.external.c.memory.set(this.ok(), 1);
    }

    fn DCTStream_readProgressiveDataUnit(&mut self, this: Ptr<DCTStream>, dcHuffTable: Ptr<DCTHuffTable>, acHuffTable: Ptr<DCTHuffTable>, prevDC: Ptr<i32>, data: Ptr<i32>) -> i32 {
        let mut run: i32 = 0;
        let mut size: i32 = 0;
        let mut amp: i32 = 0;
        let mut bit: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        i = self.external.c.memory.get(this.scanInfo().firstCoeff());
        if i == 0 {
            if self.external.c.memory.get(this.scanInfo().ah()) == 0 {
                size = self.DCTStream_readHuffSym(this, dcHuffTable);
                if size == 9999 {
                    return 0;
                }
                if size > 0 {
                    amp = self.DCTStream_readAmp(this, size);
                    if amp == 9999 {
                        return 0;
                    }
                } else {
                    amp = 0;
                }
                let value = self.external.c.memory.get(prevDC) + amp;
                self.external.c.memory.set(prevDC, value);
                self.external.c.memory.set(data, self.external.c.memory.get(data) + (value << self.external.c.memory.get(this.scanInfo().al())));
            } else {
                bit = self.DCTStream_readBit(this);
                if bit == 9999 {
                    return 0;
                }
                if bit != 0 {
                    self.external.c.memory.set(data, self.external.c.memory.get(data) + (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                }
            }
            i += 1;
        }
        if self.external.c.memory.get(this.scanInfo().lastCoeff()) == 0 {
            return 1;
        }
        if self.external.c.memory.get(this.eobRun()) > 0 {
            while i <= self.external.c.memory.get(this.scanInfo().lastCoeff()) {
                let old = i;
                i += 1;
                j = self.external.c.memory.get(self.external.c.dctZigZag.at(old));
                if self.external.c.memory.get(data.at(j)) != 0 {
                    bit = self.DCTStream_readBit(this);
                    if bit == -1 {
                        return 0;
                    }
                    if bit != 0 {
                        if self.external.c.memory.get(data.at(j)) >= 0 {
                            let place = data.at(j);
                            self.external.c.memory.set(place, self.external.c.memory.get(place) + (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                        } else {
                            let place_2 = data.at(j);
                            self.external.c.memory.set(place_2, self.external.c.memory.get(place_2) - (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                        }
                    }
                }
            }
            self.external.c.memory.set(this.eobRun(), self.external.c.memory.get(this.eobRun()) - 1);
            return 1;
        }
        while i <= self.external.c.memory.get(this.scanInfo().lastCoeff()) {
            c = self.DCTStream_readHuffSym(this, acHuffTable);
            if c == 9999 {
                return 0;
            }
            if c == 240 {
                k = 0;
                while k < 16 && i <= self.external.c.memory.get(this.scanInfo().lastCoeff()) {
                    let old_2 = i;
                    i += 1;
                    j = self.external.c.memory.get(self.external.c.dctZigZag.at(old_2));
                    if self.external.c.memory.get(data.at(j)) == 0 {
                        k += 1;
                    } else {
                        bit = self.DCTStream_readBit(this);
                        if bit == -1 {
                            return 0;
                        }
                        if bit != 0 {
                            if self.external.c.memory.get(data.at(j)) >= 0 {
                                let place_3 = data.at(j);
                                self.external.c.memory.set(place_3, self.external.c.memory.get(place_3) + (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                            } else {
                                let place_4 = data.at(j);
                                self.external.c.memory.set(place_4, self.external.c.memory.get(place_4) - (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                            }
                        }
                    }
                }
            } else if c & 15 == 0 {
                j = c >> 4;
                self.external.c.memory.set(this.eobRun(), 0);
                k = 0;
                while k < j {
                    bit = self.DCTStream_readBit(this);
                    if bit == -1 {
                        return 0;
                    }
                    self.external.c.memory.set(this.eobRun(), self.external.c.memory.get(this.eobRun()) << 1 | bit);
                    k += 1;
                }
                self.external.c.memory.set(this.eobRun(), self.external.c.memory.get(this.eobRun()) + (1_i32 << j));
                while i <= self.external.c.memory.get(this.scanInfo().lastCoeff()) {
                    let old_3 = i;
                    i += 1;
                    j = self.external.c.memory.get(self.external.c.dctZigZag.at(old_3));
                    if self.external.c.memory.get(data.at(j)) != 0 {
                        bit = self.DCTStream_readBit(this);
                        if bit == -1 {
                            return 0;
                        }
                        if bit != 0 {
                            if self.external.c.memory.get(data.at(j)) >= 0 {
                                let place_5 = data.at(j);
                                self.external.c.memory.set(place_5, self.external.c.memory.get(place_5) + (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                            } else {
                                let place_6 = data.at(j);
                                self.external.c.memory.set(place_6, self.external.c.memory.get(place_6) - (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                            }
                        }
                    }
                }
                self.external.c.memory.set(this.eobRun(), self.external.c.memory.get(this.eobRun()) - 1);
                break;
            } else {
                run = c >> 4 & 15;
                size = c & 15;
                amp = self.DCTStream_readAmp(this, size);
                if amp == 9999 {
                    return 0;
                }
                j = 0;
                k = 0;
                while k <= run && i <= self.external.c.memory.get(this.scanInfo().lastCoeff()) {
                    let old_4 = i;
                    i += 1;
                    j = self.external.c.memory.get(self.external.c.dctZigZag.at(old_4));
                    while self.external.c.memory.get(data.at(j)) != 0 && i <= self.external.c.memory.get(this.scanInfo().lastCoeff()) {
                        bit = self.DCTStream_readBit(this);
                        if bit == -1 {
                            return 0;
                        }
                        if bit != 0 {
                            if self.external.c.memory.get(data.at(j)) >= 0 {
                                let place_7 = data.at(j);
                                self.external.c.memory.set(place_7, self.external.c.memory.get(place_7) + (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                            } else {
                                let place_8 = data.at(j);
                                self.external.c.memory.set(place_8, self.external.c.memory.get(place_8) - (1_i32 << self.external.c.memory.get(this.scanInfo().al())));
                            }
                        }
                        let old_5 = i;
                        i += 1;
                        j = self.external.c.memory.get(self.external.c.dctZigZag.at(old_5));
                    }
                    k += 1;
                }
                self.external.c.memory.set(data.at(j), amp << self.external.c.memory.get(this.scanInfo().al()));
            }
        }
        1
    }

    fn DCTStream_readHuffSym(&mut self, this: Ptr<DCTStream>, table: Ptr<DCTHuffTable>) -> i32 {
        let mut code: u16 = 0;
        let mut bit: i32 = 0;
        let mut codeBits: i32 = 0;
        code = 0;
        codeBits = 0;
        'repeat: loop {
            bit = self.DCTStream_readBit(this);
            if bit == -1 {
                return 9999;
            }
            code = (((code as i32) << 1) + bit) as u16;
            codeBits += 1;
            if (code as i32) < self.external.c.memory.get(table.firstCode().at(codeBits)) as i32 {
                break 'repeat;
            }
            if (code as i32 - self.external.c.memory.get(table.firstCode().at(codeBits)) as i32) < self.external.c.memory.get(table.numCodes().at(codeBits)) as i32 {
                code = (code as i32 - self.external.c.memory.get(table.firstCode().at(codeBits)) as i32) as u16;
                return self.external.c.memory.get(table.sym().at(self.external.c.memory.get(table.firstSym().at(codeBits)) as i32 + code as i32)) as i32;
            }
            if !(codeBits < 16) {
                break;
            }
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Bad Huffman code in DCT stream"), &[]);
        9999
    }

    fn DCTStream_readAmp(&mut self, this: Ptr<DCTStream>, size: i32) -> i32 {
        let mut amp: i32 = 0;
        let mut bit: i32 = 0;
        let mut bits: i32 = 0;
        amp = 0;
        bits = 0;
        while bits < size {
            bit = self.DCTStream_readBit(this);
            if bit == -1 {
                return 9999;
            }
            amp = (amp << 1) + bit;
            bits += 1;
        }
        if amp < 1_i32 << size - 1 {
            amp -= (1_i32 << size) - 1;
        }
        amp
    }

    fn FlateStream_loadFixedCodes(&mut self, this: Ptr<FlateStream>) {
        self.external.c.memory.set(this.litCodeTab().codes(), self.external.c.memory.get(self.external.c.FlateStream_fixedLitCodeTab.codes()));
        self.external.c.memory.set(this.litCodeTab().maxLen(), self.external.c.memory.get(self.external.c.FlateStream_fixedLitCodeTab.maxLen()));
        self.external.c.memory.set(this.distCodeTab().codes(), self.external.c.memory.get(self.external.c.FlateStream_fixedDistCodeTab.codes()));
        self.external.c.memory.set(this.distCodeTab().maxLen(), self.external.c.memory.get(self.external.c.FlateStream_fixedDistCodeTab.maxLen()));
    }

    fn FlateStream_readDynamicCodes(&mut self, this: Ptr<FlateStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let codeLenCodeLengths = self.external.c.memory.local::<i32>(19);
        let codeLenCodeTab = self.external.c.memory.local::<FlateHuffmanTab>(1);
        let mut numCodeLenCodes: i32 = 0;
        let mut numLitCodes: i32 = 0;
        let mut numDistCodes: i32 = 0;
        let mut len: i32 = 0;
        let mut repeat: i32 = 0;
        let mut code: i32 = 0;
        let mut i: i32 = 0;
        self.external.c.memory.set(codeLenCodeTab.codes(), Ptr::null());
        'err: {
            numLitCodes = self.FlateStream_getCodeWord(this, 5);
            if numLitCodes == -1 {
                break 'err;
            }
            numLitCodes += 257;
            numDistCodes = self.FlateStream_getCodeWord(this, 5);
            if numDistCodes == -1 {
                break 'err;
            }
            numDistCodes += 1;
            numCodeLenCodes = self.FlateStream_getCodeWord(this, 4);
            if numCodeLenCodes == -1 {
                break 'err;
            }
            numCodeLenCodes += 4;
            if numLitCodes > 288 || numDistCodes > 30 || numCodeLenCodes > 19 {
                break 'err;
            }
            i = 0;
            while i < 19 {
                self.external.c.memory.set(codeLenCodeLengths.at(i), 0);
                i += 1;
            }
            i = 0;
            while i < numCodeLenCodes {
                let value = self.FlateStream_getCodeWord(this, 3);
                self.external.c.memory.set(codeLenCodeLengths.at(self.external.c.memory.get(self.external.c.FlateStream_codeLenCodeMap.at(i))), value);
                if value == -1 {
                    break 'err;
                }
                i += 1;
            }
            self.FlateStream_compHuffmanCodes(this, codeLenCodeLengths, 19, codeLenCodeTab);
            len = 0;
            repeat = 0;
            i = 0;
            while i < numLitCodes + numDistCodes {
                code = self.FlateStream_getHuffmanCodeWord(this, codeLenCodeTab);
                if code == -1 {
                    break 'err;
                }
                if code == 16 {
                    repeat = self.FlateStream_getCodeWord(this, 2);
                    if repeat == -1 {
                        break 'err;
                    }
                    repeat += 3;
                    if i + repeat > numLitCodes + numDistCodes {
                        break 'err;
                    }
                    while repeat > 0 {
                        let old = i;
                        i += 1;
                        self.external.c.memory.set(this.codeLengths().at(old), len);
                        repeat -= 1;
                    }
                } else if code == 17 {
                    repeat = self.FlateStream_getCodeWord(this, 3);
                    if repeat == -1 {
                        break 'err;
                    }
                    repeat += 3;
                    if i + repeat > numLitCodes + numDistCodes {
                        break 'err;
                    }
                    len = 0;
                    while repeat > 0 {
                        let old_2 = i;
                        i += 1;
                        self.external.c.memory.set(this.codeLengths().at(old_2), 0);
                        repeat -= 1;
                    }
                } else if code == 18 {
                    repeat = self.FlateStream_getCodeWord(this, 7);
                    if repeat == -1 {
                        break 'err;
                    }
                    repeat += 11;
                    if i + repeat > numLitCodes + numDistCodes {
                        break 'err;
                    }
                    len = 0;
                    while repeat > 0 {
                        let old_3 = i;
                        i += 1;
                        self.external.c.memory.set(this.codeLengths().at(old_3), 0);
                        repeat -= 1;
                    }
                } else {
                    len = code;
                    let old_4 = i;
                    i += 1;
                    self.external.c.memory.set(this.codeLengths().at(old_4), len);
                }
            }
            self.FlateStream_compHuffmanCodes(this, this.codeLengths(), numLitCodes, this.litCodeTab());
            self.FlateStream_compHuffmanCodes(this, this.codeLengths().at(numLitCodes), numDistCodes, this.distCodeTab());
            self.gfree(self.external.c.memory.get(codeLenCodeTab.codes()).cast::<Void>());
            self.external.c.memory.leave(frame);
            return 1;
        }
        let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_2, c!(b"Bad dynamic code table in flate stream"), &[]);
        self.gfree(self.external.c.memory.get(codeLenCodeTab.codes()).cast::<Void>());
        self.external.c.memory.leave(frame);
        0
    }

    fn BufStream_init(&mut self, this: Ptr<BufStream>, strA: Ptr<Stream>, bufSizeA: i32) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 15);
        self.external.c.memory.set(this.bufSize(), bufSizeA);
        let value = self.gmallocn(self.external.c.memory.get(this.bufSize()), 4).cast::<i32>();
        self.external.c.memory.set(this.buf(), value);
    }

    fn DCTStream_readBit(&mut self, this: Ptr<DCTStream>) -> i32 {
        let mut bit: i32 = 0;
        let mut c: i32 = 0;
        let mut c2: i32 = 0;
        if self.external.c.memory.get(this.inputBits()) == 0 {
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
            if c == -1 {
                return -1;
            }
            if c == 255 {
                loop {
                    c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                    if c2 != 255 {
                        break;
                    }
                }
                if c2 != 0 {
                    let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value, c!(b"Bad DCT data: missing 00 after ff"), &[]);
                    return -1;
                }
            }
            self.external.c.memory.set(this.inputBuf(), c);
            self.external.c.memory.set(this.inputBits(), 8);
        }
        bit = self.external.c.memory.get(this.inputBuf()) >> self.external.c.memory.get(this.inputBits()) - 1 & 1;
        self.external.c.memory.set(this.inputBits(), self.external.c.memory.get(this.inputBits()) - 1);
        bit
    }

    fn FlateStream_compHuffmanCodes(&mut self, this: Ptr<FlateStream>, lengths: Ptr<i32>, n: i32, tab: Ptr<FlateHuffmanTab>) {
        let mut tabSize: i32 = 0;
        let mut len: i32 = 0;
        let mut code: i32 = 0;
        let mut code2: i32 = 0;
        let mut skip: i32 = 0;
        let mut val: i32 = 0;
        let mut i: i32 = 0;
        let mut t: i32 = 0;
        self.external.c.memory.set(tab.maxLen(), 0);
        val = 0;
        while val < n {
            if self.external.c.memory.get(lengths.at(val)) > self.external.c.memory.get(tab.maxLen()) {
                self.external.c.memory.set(tab.maxLen(), self.external.c.memory.get(lengths.at(val)));
            }
            val += 1;
        }
        tabSize = 1_i32 << self.external.c.memory.get(tab.maxLen());
        let value = self.gmallocn(tabSize, 4).cast::<FlateCode>();
        self.external.c.memory.set(tab.codes(), value);
        i = 0;
        while i < tabSize {
            self.external.c.memory.set(self.external.c.memory.get(tab.codes()).at(i).len(), 0);
            self.external.c.memory.set(self.external.c.memory.get(tab.codes()).at(i).val(), 0);
            i += 1;
        }
        len = 1;
        code = 0;
        skip = 2;
        while len <= self.external.c.memory.get(tab.maxLen()) {
            val = 0;
            while val < n {
                if self.external.c.memory.get(lengths.at(val)) == len {
                    code2 = 0;
                    t = code;
                    i = 0;
                    while i < len {
                        code2 = code2 << 1 | t & 1;
                        t >>= 1;
                        i += 1;
                    }
                    i = code2;
                    while i < tabSize {
                        self.external.c.memory.set(self.external.c.memory.get(tab.codes()).at(i).len(), len as u16);
                        self.external.c.memory.set(self.external.c.memory.get(tab.codes()).at(i).val(), val as u16);
                        i += skip;
                    }
                    code += 1;
                }
                val += 1;
            }
            len += 1;
            code <<= 1;
            skip <<= 1;
        }
    }

    pub(crate) fn BufStream_lookChar_2(&mut self, this: Ptr<BufStream>, idx: i32) -> i32 {
        self.external.c.memory.get(self.external.c.memory.get(this.buf()).at(idx))
    }
}
