//! From `Lexer`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Lexer_new(&mut self, xref: Ptr<XRef>, str: Ptr<Stream>) -> Ptr<Lexer> {
        let made: Ptr<Lexer> = self.external.c.memory.malloc(168).cast::<Lexer>();
        self.Lexer_init(made, xref, str);
        made
    }

    fn Lexer_init(&mut self, this: Ptr<Lexer>, xref: Ptr<XRef>, str: Ptr<Stream>) {
        let frame = self.external.c.memory.enter();
        let obj = self.external.c.memory.local::<Object>(1);
        self.Object_init(this.curStr());
        self.Object_init(obj);
        self.Object_initStream(this.curStr(), str);
        let value = self.Array_new(xref);
        self.external.c.memory.set(this.streams(), value);
        let value_2 = self.Object_copy(this.curStr(), obj);
        self.Array_add(self.external.c.memory.get(this.streams()), value_2);
        self.external.c.memory.set(this.strPtr(), 0);
        self.external.c.memory.set(this.freeArray(), 1);
        self.Object_streamReset(this.curStr());
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn Lexer_getObj(&mut self, this: Ptr<Lexer>, obj: Ptr<Object>) -> Ptr<Object> {
        let mut p: Ptr<i8> = Ptr::null();
        let mut c: i32 = 0;
        let mut c2: i32 = 0;
        let mut comment: i32 = 0;
        let mut neg: i32 = 0;
        let mut doubleMinus: i32 = 0;
        let mut done: i32 = 0;
        let mut invalid: i32 = 0;
        let mut numParen: i32 = 0;
        let mut xi: i32 = 0;
        let mut xf: f64 = 0.0;
        let mut scale: f64 = 0.0;
        let mut s: Ptr<GString> = Ptr::null();
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        comment = 0;
        while true {
            c = self.Lexer_getChar(this);
            if c == -1 {
                return self.Object_initEOF(obj);
            }
            if comment != 0 {
                if c == b'\r' as i32 || c == b'\n' as i32 {
                    comment = 0;
                }
            } else if c == b'%' as i32 {
                comment = 1;
            } else if self.external.c.memory.get(self.external.c.specialChars.at(c)) as i32 != 1 {
                break;
            }
        }
        'select: {
            match c {
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 43 | 45 | 46 => {
                    neg = 0;
                    doubleMinus = 0;
                    xi = 0;
                    xf = xi as f64;
                    'doreal: {
                        if c == b'+' as i32 {

                        } else if c == b'-' as i32 {
                            neg = 1;
                            if self.Lexer_lookChar(this) == b'-' as i32 {
                                doubleMinus = 1;
                                loop {
                                    self.Lexer_getChar(this);
                                    if self.Lexer_lookChar(this) != b'-' as i32 {
                                        break;
                                    }
                                }
                            }
                        } else if c == b'.' as i32 {
                            break 'doreal;
                        } else {
                            xi = c - b'0' as i32;
                            xf = xi as f64;
                        }
                        while true {
                            c = self.Lexer_lookChar(this);
                            if self.external.c.memory.isdigit(c) != 0 {
                                self.Lexer_getChar(this);
                                xi = xi * 10 + (c - b'0' as i32);
                                if xf < 1.0E+20 {
                                    xf = xf * 10.0 + (c - b'0' as i32) as f64;
                                }
                            } else if c == b'.' as i32 {
                                self.Lexer_getChar(this);
                                break 'doreal;
                            } else {
                                break;
                            }
                        }
                        while {
                            c = self.Lexer_lookChar(this);
                            c == b'-' as i32 || self.external.c.memory.isdigit(c) != 0
                        } {
                            self.Lexer_getChar(this);
                        }
                        if neg != 0 {
                            xi = -xi;
                        }
                        if doubleMinus != 0 {
                            xi = 0;
                        }
                        self.Object_initInt(obj, xi);
                        break 'select;
                    }
                    scale = 0.10000000000000001;
                    while true {
                        c = self.Lexer_lookChar(this);
                        if c == b'-' as i32 {
                            let value = self.Lexer_getPos(this);
                            self.c_error(0, value, c!(b"Badly formatted number"), &[]);
                            self.Lexer_getChar(this);
                            continue;
                        }
                        if self.external.c.memory.isdigit(c) == 0 {
                            break;
                        }
                        self.Lexer_getChar(this);
                        xf = xf + scale * (c - b'0' as i32) as f64;
                        scale *= 0.10000000000000001;
                    }
                    while {
                        c = self.Lexer_lookChar(this);
                        c == b'-' as i32 || self.external.c.memory.isdigit(c) != 0
                    } {
                        self.Lexer_getChar(this);
                    }
                    if neg != 0 {
                        xf = -xf;
                    }
                    self.Object_initReal(obj, xf);
                }
                40 => {
                    p = this.tokBuf();
                    n = 0;
                    numParen = 1;
                    done = 0;
                    s = Ptr::null();
                    loop {
                        c2 = -1;
                        c = self.Lexer_getChar(this);
                        match c {
                            -1 => {
                                let value_2 = self.Lexer_getPos(this);
                                self.c_error(1, value_2, c!(b"Unterminated string"), &[]);
                                done = 1;
                            }
                            40 => {
                                numParen += 1;
                                c2 = c;
                            }
                            41 => {
                                numParen -= 1;
                                if numParen == 0 {
                                    done = 1;
                                } else {
                                    c2 = c;
                                }
                            }
                            13 => {
                                c = self.Lexer_lookChar(this);
                                if c == b'\n' as i32 {
                                    self.Lexer_getChar(this);
                                }
                                c2 = b'\n' as i32;
                            }
                            92 => {
                                c = self.Lexer_getChar(this);
                                match c {
                                    110 => {
                                        c2 = b'\n' as i32;
                                    }
                                    114 => {
                                        c2 = b'\r' as i32;
                                    }
                                    116 => {
                                        c2 = b'\t' as i32;
                                    }
                                    98 => {
                                        c2 = b'\x08' as i32;
                                    }
                                    102 => {
                                        c2 = b'\x0c' as i32;
                                    }
                                    92 | 40 | 41 => {
                                        c2 = c;
                                    }
                                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 => {
                                        c2 = c - b'0' as i32;
                                        c = self.Lexer_lookChar(this);
                                        if c >= b'0' as i32 && c <= b'7' as i32 {
                                            self.Lexer_getChar(this);
                                            c2 = (c2 << 3) + (c - b'0' as i32);
                                            c = self.Lexer_lookChar(this);
                                            if c >= b'0' as i32 && c <= b'7' as i32 {
                                                self.Lexer_getChar(this);
                                                c2 = (c2 << 3) + (c - b'0' as i32);
                                            }
                                        }
                                    }
                                    13 => {
                                        c = self.Lexer_lookChar(this);
                                        if c == b'\n' as i32 {
                                            self.Lexer_getChar(this);
                                        }
                                    }
                                    10 => {

                                    }
                                    -1 => {
                                        let value_3 = self.Lexer_getPos(this);
                                        self.c_error(1, value_3, c!(b"Unterminated string"), &[]);
                                        done = 1;
                                    }
                                    _ => {
                                        c2 = c;
                                    }
                                }
                            }
                            _ => {
                                c2 = c;
                            }
                        }
                        if c2 != -1 {
                            if n == 128 {
                                if s.is_null() {
                                    s = self.GString_new_3(this.tokBuf(), 128);
                                } else {
                                    self.GString_append_4(s, this.tokBuf(), 128);
                                }
                                p = this.tokBuf();
                                n = 0;
                            }
                            let old = p;
                            p = old.at(1);
                            self.external.c.memory.set(old, c2 as i8);
                            n += 1;
                        }
                        if done != 0 {
                            break;
                        }
                    }
                    if s.is_null() {
                        s = self.GString_new_3(this.tokBuf(), n);
                    } else {
                        self.GString_append_4(s, this.tokBuf(), n);
                    }
                    self.Object_initString(obj, s);
                }
                47 => {
                    p = this.tokBuf();
                    n = 0;
                    s = Ptr::null();
                    invalid = 0;
                    while {
                        c = self.Lexer_lookChar(this);
                        c != -1 && self.external.c.memory.get(self.external.c.specialChars.at(c)) == 0
                    } {
                        self.Lexer_getChar(this);
                        'notescchar: {
                            if c == b'#' as i32 {
                                c2 = self.Lexer_lookChar(this);
                                if c2 >= b'0' as i32 && c2 <= b'9' as i32 {
                                    c = c2 - b'0' as i32;
                                } else if c2 >= b'A' as i32 && c2 <= b'F' as i32 {
                                    c = c2 - b'A' as i32 + 10;
                                } else if c2 >= b'a' as i32 && c2 <= b'f' as i32 {
                                    c = c2 - b'a' as i32 + 10;
                                } else {
                                    let value_4 = self.Lexer_getPos(this);
                                    self.c_error(1, value_4, c!(b"Invalid hex escape in name"), &[]);
                                    break 'notescchar;
                                }
                                self.Lexer_getChar(this);
                                c2 = self.Lexer_lookChar(this);
                                if c2 >= b'0' as i32 && c2 <= b'9' as i32 {
                                    c = (c << 4) + (c2 - b'0' as i32);
                                } else if c2 >= b'A' as i32 && c2 <= b'F' as i32 {
                                    c = (c << 4) + (c2 - b'A' as i32 + 10);
                                } else if c2 >= b'a' as i32 && c2 <= b'f' as i32 {
                                    c = (c << 4) + (c2 - b'a' as i32 + 10);
                                } else {
                                    let value_5 = self.Lexer_getPos(this);
                                    self.c_error(1, value_5, c!(b"Invalid hex escape in name"), &[]);
                                    break 'notescchar;
                                }
                                self.Lexer_getChar(this);
                                if c == 0 {
                                    invalid = 1;
                                }
                            }
                        }
                        n += 1;
                        if n < 128 {
                            let old_2 = p;
                            p = old_2.at(1);
                            self.external.c.memory.set(old_2, c as i8);
                        } else if n == 128 {
                            self.external.c.memory.set(p, c as i8);
                            s = self.GString_new_3(this.tokBuf(), n);
                        } else {
                            self.GString_append(s, c as i8);
                        }
                    }
                    if invalid != 0 {
                        let value_6 = self.Lexer_getPos(this);
                        self.c_error(1, value_6, c!(b"Null character in name"), &[]);
                        self.Object_initError(obj);
                        if !s.is_null() {
                            self.GString_delete(s);
                        }
                    } else if n < 128 {
                        self.external.c.memory.set(p, b'\0' as i8);
                        self.Object_initName(obj, this.tokBuf());
                    } else {
                        let value_7 = self.GString_getCString(s);
                        self.Object_initName(obj, value_7);
                        self.GString_delete(s);
                    }
                }
                91 | 93 => {
                    self.external.c.memory.set(this.tokBuf(), c as i8);
                    self.external.c.memory.set(this.tokBuf().at(1), b'\0' as i8);
                    self.Object_initCmd(obj, this.tokBuf());
                }
                60 => {
                    c = self.Lexer_lookChar(this);
                    if c == b'<' as i32 {
                        self.Lexer_getChar(this);
                        self.external.c.memory.set(this.tokBuf().at(1), b'<' as i8);
                        self.external.c.memory.set(this.tokBuf(), b'<' as i8);
                        self.external.c.memory.set(this.tokBuf().at(2), b'\0' as i8);
                        self.Object_initCmd(obj, this.tokBuf());
                    } else {
                        p = this.tokBuf();
                        n = 0;
                        m = n;
                        c2 = 0;
                        s = Ptr::null();
                        while true {
                            c = self.Lexer_getChar(this);
                            if c == b'>' as i32 {
                                break;
                            } else if c == -1 {
                                let value_8 = self.Lexer_getPos(this);
                                self.c_error(1, value_8, c!(b"Unterminated hex string"), &[]);
                                break;
                            } else if self.external.c.memory.get(self.external.c.specialChars.at(c)) as i32 != 1 {
                                c2 = c2 << 4;
                                if c >= b'0' as i32 && c <= b'9' as i32 {
                                    c2 += c - b'0' as i32;
                                } else if c >= b'A' as i32 && c <= b'F' as i32 {
                                    c2 += c - b'A' as i32 + 10;
                                } else if c >= b'a' as i32 && c <= b'f' as i32 {
                                    c2 += c - b'a' as i32 + 10;
                                } else {
                                    let value_9 = self.Lexer_getPos(this);
                                    self.c_error(1, value_9, c!(b"Illegal character <{0:02x}> in hex string"), &[c.into()]);
                                }
                                m += 1;
                                if m == 2 {
                                    if n == 128 {
                                        if s.is_null() {
                                            s = self.GString_new_3(this.tokBuf(), 128);
                                        } else {
                                            self.GString_append_4(s, this.tokBuf(), 128);
                                        }
                                        p = this.tokBuf();
                                        n = 0;
                                    }
                                    let old_3 = p;
                                    p = old_3.at(1);
                                    self.external.c.memory.set(old_3, c2 as i8);
                                    n += 1;
                                    c2 = 0;
                                    m = 0;
                                }
                            }
                        }
                        if s.is_null() {
                            s = self.GString_new_3(this.tokBuf(), n);
                        } else {
                            self.GString_append_4(s, this.tokBuf(), n);
                        }
                        if m == 1 {
                            self.GString_append(s, (c2 << 4) as i8);
                        }
                        self.Object_initString(obj, s);
                    }
                }
                62 => {
                    c = self.Lexer_lookChar(this);
                    if c == b'>' as i32 {
                        self.Lexer_getChar(this);
                        self.external.c.memory.set(this.tokBuf().at(1), b'>' as i8);
                        self.external.c.memory.set(this.tokBuf(), b'>' as i8);
                        self.external.c.memory.set(this.tokBuf().at(2), b'\0' as i8);
                        self.Object_initCmd(obj, this.tokBuf());
                    } else {
                        let value_10 = self.Lexer_getPos(this);
                        self.c_error(1, value_10, c!(b"Illegal character '>'"), &[]);
                        self.Object_initError(obj);
                    }
                }
                41 | 123 | 125 => {
                    let value_11 = self.Lexer_getPos(this);
                    self.c_error(1, value_11, c!(b"Illegal character '{0:c}'"), &[c.into()]);
                    self.Object_initError(obj);
                }
                _ => {
                    p = this.tokBuf();
                    let old_4 = p;
                    p = old_4.at(1);
                    self.external.c.memory.set(old_4, c as i8);
                    n = 1;
                    while {
                        c = self.Lexer_lookChar(this);
                        c != -1 && self.external.c.memory.get(self.external.c.specialChars.at(c)) == 0
                    } {
                        self.Lexer_getChar(this);
                        n += 1;
                        if n == 128 {
                            let value_12 = self.Lexer_getPos(this);
                            self.c_error(1, value_12, c!(b"Command token too long"), &[]);
                            break;
                        }
                        let old_5 = p;
                        p = old_5.at(1);
                        self.external.c.memory.set(old_5, c as i8);
                    }
                    self.external.c.memory.set(p, b'\0' as i8);
                    if self.external.c.memory.get(this.tokBuf()) as i32 == b't' as i32 && self.external.c.memory.strcmp(this.tokBuf(), c!(b"true")) == 0 {
                        self.Object_initBool(obj, 1);
                    } else if self.external.c.memory.get(this.tokBuf()) as i32 == b'f' as i32 && self.external.c.memory.strcmp(this.tokBuf(), c!(b"false")) == 0 {
                        self.Object_initBool(obj, 0);
                    } else if self.external.c.memory.get(this.tokBuf()) as i32 == b'n' as i32 && self.external.c.memory.strcmp(this.tokBuf(), c!(b"null")) == 0 {
                        self.Object_initNull(obj);
                    } else {
                        self.Object_initCmd(obj, this.tokBuf());
                    }
                }
            }
        }
        obj
    }

    pub(crate) fn Lexer_getChar(&mut self, this: Ptr<Lexer>) -> i32 {
        let mut c: i32 = 0;
        c = -1;
        while self.Object_isNone(this.curStr()) == 0 && {
            c = self.Object_streamGetChar(this.curStr());
            c == -1
        } {
            self.Object_streamClose(this.curStr());
            self.Object_free(this.curStr());
            self.external.c.memory.set(this.strPtr(), self.external.c.memory.get(this.strPtr()) + 1);
            if self.external.c.memory.get(this.strPtr()) < self.Array_getLength(self.external.c.memory.get(this.streams())) {
                self.Array_get(self.external.c.memory.get(this.streams()), self.external.c.memory.get(this.strPtr()), this.curStr(), 0);
                self.Object_streamReset(this.curStr());
            }
        }
        c
    }

    fn Lexer_lookChar(&mut self, this: Ptr<Lexer>) -> i32 {
        if self.Object_isNone(this.curStr()) != 0 {
            return -1;
        }
        self.Object_streamLookChar(this.curStr())
    }

    pub(crate) fn Lexer_skipToNextLine(&mut self, this: Ptr<Lexer>) {
        let mut c: i32 = 0;
        while true {
            c = self.Lexer_getChar(this);
            if c == -1 || c == b'\n' as i32 {
                return;
            }
            if c == b'\r' as i32 {
                c = self.Lexer_lookChar(this);
                if c == b'\n' as i32 {
                    self.Lexer_getChar(this);
                }
                return;
            }
        }
    }

    pub(crate) fn Lexer_isSpace(&mut self, c: i32) -> i32 {
        i32::from(c >= 0 && c <= 255 && self.external.c.memory.get(self.external.c.specialChars.at(c)) as i32 == 1)
    }

    pub(crate) fn Lexer_drop(&mut self, this: Ptr<Lexer>) {
        if self.Object_isNone(this.curStr()) == 0 {
            self.Object_streamClose(this.curStr());
            self.Object_free(this.curStr());
        }
        if self.external.c.memory.get(this.freeArray()) != 0 {
            self.Array_delete(self.external.c.memory.get(this.streams()));
        }
    }

    pub(crate) fn Lexer_skipToEOF(&mut self, this: Ptr<Lexer>) {
        while self.Lexer_getChar(this) != -1 {

        }
    }
}
