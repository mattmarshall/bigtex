//! From `Parser`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Parser_new(&mut self, xrefA: Ptr<XRef>, lexerA: Ptr<Lexer>, allowStreamsA: i32) -> Ptr<Parser> {
        let made: Ptr<Parser> = self.external.c.memory.malloc(64).cast::<Parser>();
        self.Parser_init(made, xrefA, lexerA, allowStreamsA);
        made
    }

    pub(crate) fn Parser_getObj(&mut self, this: Ptr<Parser>, obj: Ptr<Object>, simpleOnly: i32, fileKey: Ptr<u8>, encAlgorithm: u32, keyLength: i32, objNum: i32, objGen: i32, recursion: i32) -> Ptr<Object> {
        let frame = self.external.c.memory.enter();
        let obj2 = self.external.c.memory.local::<Object>(1);
        let mut key: Ptr<i8> = Ptr::null();
        let mut str: Ptr<Stream> = Ptr::null();
        self.Object_init(obj2);
        let mut num: i32 = 0;
        let mut decrypt: Ptr<DecryptStream> = Ptr::null();
        let mut s: Ptr<GString> = Ptr::null();
        let mut s2: Ptr<GString> = Ptr::null();
        let mut c: i32 = 0;
        if self.external.c.memory.get(this.inlineImg()) == 2 {
            self.Object_free(this.buf1());
            self.Object_free(this.buf2());
            self.Lexer_getObj(self.external.c.memory.get(this.lexer()), this.buf1());
            self.Lexer_getObj(self.external.c.memory.get(this.lexer()), this.buf2());
            self.external.c.memory.set(this.inlineImg(), 0);
        }
        if simpleOnly == 0 && recursion < 500 && self.Object_isCmd_2(this.buf1(), c!(b"[")) != 0 {
            self.Parser_shift(this);
            self.Object_initArray(obj, self.external.c.memory.get(this.xref()));
            while self.Object_isCmd_2(this.buf1(), c!(b"]")) == 0 && self.Object_isEOF(this.buf1()) == 0 {
                let value = self.Parser_getObj(this, obj2, 0, fileKey, encAlgorithm, keyLength, objNum, objGen, recursion + 1);
                self.Object_arrayAdd(obj, value);
            }
            if self.Object_isEOF(this.buf1()) != 0 {
                let value_2 = self.Parser_getPos(this);
                self.c_error(1, value_2, c!(b"End of file inside array"), &[]);
            }
            self.Parser_shift(this);
        } else if simpleOnly == 0 && recursion < 500 && self.Object_isCmd_2(this.buf1(), c!(b"<<")) != 0 {
            self.Parser_shift(this);
            self.Object_initDict(obj, self.external.c.memory.get(this.xref()));
            while self.Object_isCmd_2(this.buf1(), c!(b">>")) == 0 && self.Object_isEOF(this.buf1()) == 0 {
                if self.Object_isName(this.buf1()) == 0 {
                    let value_3 = self.Parser_getPos(this);
                    self.c_error(1, value_3, c!(b"Dictionary key must be a name object"), &[]);
                    self.Parser_shift(this);
                } else {
                    let value_4 = self.Object_getName(this.buf1());
                    key = self.copyString(value_4);
                    self.Parser_shift(this);
                    if self.Object_isEOF(this.buf1()) != 0 || self.Object_isError(this.buf1()) != 0 {
                        self.gfree(key.cast::<Void>());
                        break;
                    }
                    let value_5 = self.Parser_getObj(this, obj2, 0, fileKey, encAlgorithm, keyLength, objNum, objGen, recursion + 1);
                    self.Object_dictAdd(obj, key, value_5);
                }
            }
            if self.Object_isEOF(this.buf1()) != 0 {
                let value_6 = self.Parser_getPos(this);
                self.c_error(1, value_6, c!(b"End of file inside dictionary"), &[]);
            }
            if self.external.c.memory.get(this.allowStreams()) != 0 && self.Object_isCmd_2(this.buf2(), c!(b"stream")) != 0 {
                str = self.Parser_makeStream(this, obj, fileKey, encAlgorithm, keyLength, objNum, objGen, recursion + 1);
                if !str.is_null() {
                    self.Object_initStream(obj, str);
                } else {
                    self.Object_free(obj);
                    self.Object_initError(obj);
                }
            } else {
                self.Parser_shift(this);
            }
        } else if self.Object_isInt(this.buf1()) != 0 {
            num = self.Object_getInt(this.buf1());
            self.Parser_shift(this);
            if self.Object_isInt(this.buf1()) != 0 && self.Object_isCmd_2(this.buf2(), c!(b"R")) != 0 {
                let value_7 = self.Object_getInt(this.buf1());
                self.Object_initRef(obj, num, value_7);
                self.Parser_shift(this);
                self.Parser_shift(this);
            } else {
                self.Object_initInt(obj, num);
            }
        } else if self.Object_isString(this.buf1()) != 0 && !fileKey.is_null() {
            s = self.Object_getString(this.buf1());
            s2 = self.GString_new();
            self.Object_initNull(obj2);
            let value_8 = self.GString_getCString(s);
            let value_9 = self.GString_getLength(s) as u32;
            let value_10 = self.MemStream_new(value_8, 0, value_9, obj2).cast::<Stream>();
            decrypt = self.DecryptStream_new(value_10, fileKey, encAlgorithm, keyLength, objNum, objGen);
            self.Stream_reset_virtual(decrypt.cast::<Stream>());
            while {
                c = self.Stream_getChar_virtual(decrypt.cast::<Stream>());
                c != -1
            } {
                self.GString_append(s2, c as i8);
            }
            self.DecryptStream_delete(decrypt);
            self.Object_initString(obj, s2);
            self.Parser_shift(this);
        } else {
            self.Object_copy(this.buf1(), obj);
            self.Parser_shift(this);
        }
        let result = obj;
        self.external.c.memory.leave(frame);
        result
    }

    fn Parser_init(&mut self, this: Ptr<Parser>, xrefA: Ptr<XRef>, lexerA: Ptr<Lexer>, allowStreamsA: i32) {
        self.Object_init(this.buf1());
        self.Object_init(this.buf2());
        self.external.c.memory.set(this.xref(), xrefA);
        self.external.c.memory.set(this.lexer(), lexerA);
        self.external.c.memory.set(this.inlineImg(), 0);
        self.external.c.memory.set(this.allowStreams(), allowStreamsA);
        self.Lexer_getObj(self.external.c.memory.get(this.lexer()), this.buf1());
        self.Lexer_getObj(self.external.c.memory.get(this.lexer()), this.buf2());
    }

    fn Parser_shift(&mut self, this: Ptr<Parser>) {
        if self.external.c.memory.get(this.inlineImg()) > 0 {
            if self.external.c.memory.get(this.inlineImg()) < 2 {
                self.external.c.memory.set(this.inlineImg(), self.external.c.memory.get(this.inlineImg()) + 1);
            } else {
                self.external.c.memory.set(this.inlineImg(), 0);
            }
        } else if self.Object_isCmd_2(this.buf2(), c!(b"ID")) != 0 {
            self.Lexer_skipChar(self.external.c.memory.get(this.lexer()));
            self.external.c.memory.set(this.inlineImg(), 1);
        }
        self.Object_free(this.buf1());
        self.external.c.memory.copy(this.buf1(), this.buf2());
        if self.external.c.memory.get(this.inlineImg()) > 0 {
            self.Object_initNull(this.buf2());
        } else {
            self.Lexer_getObj(self.external.c.memory.get(this.lexer()), this.buf2());
        }
    }

    fn Parser_makeStream(&mut self, this: Ptr<Parser>, dict: Ptr<Object>, fileKey: Ptr<u8>, encAlgorithm: u32, keyLength: i32, objNum: i32, objGen: i32, recursion: i32) -> Ptr<Stream> {
        let frame = self.external.c.memory.enter();
        let endPos = self.external.c.memory.local::<i64>(1);
        let obj = self.external.c.memory.local::<Object>(1);
        let endstreamBuf = self.external.c.memory.local::<i8>(8);
        let endstreamBuf_2 = self.external.c.memory.local::<i8>(8);
        let obj_2 = self.external.c.memory.local::<Object>(1);
        let obj_3 = self.external.c.memory.local::<Object>(1);
        let obj2 = self.external.c.memory.local::<Object>(1);
        self.Lexer_skipToNextLine(self.external.c.memory.get(this.lexer()));
        let mut curStr: Ptr<Stream> = self.Lexer_getStream(self.external.c.memory.get(this.lexer()));
        if curStr.is_null() {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        let pos: i64 = self.Stream_getPos_virtual(curStr);
        let mut haveLength: i32 = 0;
        let mut length: i64 = 0;
        if !self.external.c.memory.get(this.xref()).is_null() && self.XRef_getStreamEnd(self.external.c.memory.get(this.xref()), pos, endPos) != 0 {
            length = self.external.c.memory.get(endPos) - pos;
            haveLength = 1;
        } else {
            self.Object_init(obj);
            self.Object_dictLookup(dict, c!(b"Length"), obj, recursion);
            if self.Object_isInt(obj) != 0 {
                length = self.Object_getInt(obj) as u32 as i64;
                haveLength = 1;
            } else {
                let value = self.Parser_getPos(this);
                self.c_error(1, value, c!(b"Missing or invalid 'Length' attribute in stream"), &[]);
            }
            self.Object_free(obj);
        }
        if self.Lexer_getStream(self.external.c.memory.get(this.lexer())).is_null() {
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        let value_2 = self.Lexer_getStream(self.external.c.memory.get(this.lexer()));
        let value_3 = self.Stream_getBaseStream_virtual(value_2).cast::<Stream>();
        let baseStr: Ptr<BaseStream> = self.Stream_copy_virtual(value_3).cast::<BaseStream>();
        if haveLength == 0 {
            let mut foundEndstream: i32 = 0;
            curStr = self.Lexer_getStream(self.external.c.memory.get(this.lexer()));
            if !curStr.is_null() {
                let mut c: i32 = 0;
                while {
                    c = self.Stream_getChar_virtual(curStr);
                    c != -1
                } {
                    if c == b'e' as i32 && self.Stream_getBlock_virtual(curStr, endstreamBuf, 8) == 8 && self.external.c.memory.memcmp(endstreamBuf.cast::<Void>(), c!(b"ndstream").cast::<Void>(), 8) == 0 {
                        length = self.Stream_getPos_virtual(curStr) - 9 - pos;
                        foundEndstream = 1;
                        break;
                    }
                }
            }
            if foundEndstream == 0 {
                let value_4 = self.Parser_getPos(this);
                self.c_error(1, value_4, c!(b"Couldn't find 'endstream' for stream"), &[]);
                self.BaseStream_delete(baseStr);
                let result_3 = Ptr::null();
                self.external.c.memory.leave(frame);
                return result_3;
            }
        }
        let mut str: Ptr<Stream> = self.BaseStream_makeSubStream_virtual(baseStr, pos, 1, length, dict);
        if haveLength != 0 {
            self.Lexer_setPos(self.external.c.memory.get(this.lexer()), pos + length, 0);
            let mut foundEndstream: i32 = 0;
            curStr = self.Lexer_getStream(self.external.c.memory.get(this.lexer()));
            if !curStr.is_null() {
                let mut c: i32 = 0;
                let mut i: i32 = 0;
                'repeat: while i < 100 {
                    c = self.Stream_getChar_virtual(curStr);
                    if self.Lexer_isSpace(c) == 0 {
                        break 'repeat;
                    }
                    i += 1;
                }
                if c == b'e' as i32 {
                    if self.Stream_getBlock_virtual(curStr, endstreamBuf_2, 8) == 8 && self.external.c.memory.memcmp(endstreamBuf_2.cast::<Void>(), c!(b"ndstream").cast::<Void>(), 8) == 0 {
                        foundEndstream = 1;
                    }
                }
            }
            if foundEndstream == 0 {
                let value_5 = self.Parser_getPos(this);
                self.c_error(1, value_5, c!(b"Missing 'endstream'"), &[]);
                self.Object_init(obj_2);
                self.Object_copy(dict, obj_2);
                self.Stream_delete(str);
                length += 5000;
                str = self.BaseStream_makeSubStream_virtual(baseStr, pos, 1, length, obj_2);
            }
        }
        self.BaseStream_delete(baseStr);
        if !fileKey.is_null() {
            let mut encrypted: i32 = 1;
            self.Object_init(obj_3);
            self.Object_dictLookup(dict, c!(b"Filter"), obj_3, recursion);
            if self.Object_isName_2(obj_3, c!(b"Crypt")) != 0 {
                encrypted = 0;
            } else if self.Object_isArray(obj_3) != 0 && self.Object_arrayGetLength(obj_3) >= 1 {
                self.Object_init(obj2);
                let value_6 = self.Object_arrayGet(obj_3, 0, obj2, 0);
                if self.Object_isName_2(value_6, c!(b"Crypt")) != 0 {
                    encrypted = 0;
                }
                self.Object_free(obj2);
            }
            self.Object_free(obj_3);
            if encrypted != 0 {
                str = self.DecryptStream_new(str, fileKey, encAlgorithm, keyLength, objNum, objGen).cast::<Stream>();
            }
        }
        str = self.Stream_addFilters(str, dict, recursion);
        let result_4 = str;
        self.external.c.memory.leave(frame);
        result_4
    }

    pub(crate) fn Parser_drop(&mut self, this: Ptr<Parser>) {
        self.Object_free(this.buf1());
        self.Object_free(this.buf2());
        self.Lexer_delete(self.external.c.memory.get(this.lexer()));
    }
}
