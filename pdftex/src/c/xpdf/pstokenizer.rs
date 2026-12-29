//! From `PSTokenizer`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn PSTokenizer_new(&mut self, getCharFuncA: Function, dataA: Ptr<Void>) -> Ptr<PSTokenizer> {
        let made: Ptr<PSTokenizer> = self.external.c.memory.malloc(24).cast::<PSTokenizer>();
        self.PSTokenizer_init(made, getCharFuncA, dataA);
        made
    }

    pub(crate) fn PSTokenizer_getToken(&mut self, this: Ptr<PSTokenizer>, buf: Ptr<i8>, size: i32, length: Ptr<i32>) -> i32 {
        let mut comment: i32 = 0;
        let mut backslash: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        comment = 0;
        while true {
            c = self.PSTokenizer_getChar(this);
            if c == -1 {
                self.external.c.memory.set(buf, b'\0' as i8);
                self.external.c.memory.set(length, 0);
                return 0;
            }
            if comment != 0 {
                if c == b'\n' as i32 || c == b'\r' as i32 {
                    comment = 0;
                }
            } else if c == b'%' as i32 {
                comment = 1;
            } else if self.external.c.memory.get(self.external.c.PSTokenizer_specialChars.at(c)) as i32 != 1 {
                break;
            }
        }
        i = 0;
        let old = i;
        i += 1;
        self.external.c.memory.set(buf.at(old), c as i8);
        if c == b'(' as i32 {
            backslash = 0;
            while {
                c = self.PSTokenizer_lookChar(this);
                c != -1
            } {
                if i < size - 1 {
                    let old_2 = i;
                    i += 1;
                    self.external.c.memory.set(buf.at(old_2), c as i8);
                }
                self.PSTokenizer_getChar(this);
                if c == b'\\' as i32 {
                    backslash = 1;
                } else if backslash == 0 && c == b')' as i32 {
                    break;
                } else {
                    backslash = 0;
                }
            }
        } else if c == b'<' as i32 {
            while {
                c = self.PSTokenizer_lookChar(this);
                c != -1
            } {
                self.PSTokenizer_getChar(this);
                if i < size - 1 && self.external.c.memory.get(self.external.c.PSTokenizer_specialChars.at(c)) as i32 != 1 {
                    let old_3 = i;
                    i += 1;
                    self.external.c.memory.set(buf.at(old_3), c as i8);
                }
                if c == b'>' as i32 {
                    break;
                }
            }
        } else if c != b'[' as i32 && c != b']' as i32 {
            while {
                c = self.PSTokenizer_lookChar(this);
                c != -1 && self.external.c.memory.get(self.external.c.PSTokenizer_specialChars.at(c)) == 0
            } {
                self.PSTokenizer_getChar(this);
                if i < size - 1 {
                    let old_4 = i;
                    i += 1;
                    self.external.c.memory.set(buf.at(old_4), c as i8);
                }
            }
        }
        self.external.c.memory.set(buf.at(i), b'\0' as i8);
        self.external.c.memory.set(length, i);
        1
    }

    fn PSTokenizer_init(&mut self, this: Ptr<PSTokenizer>, getCharFuncA: Function, dataA: Ptr<Void>) {
        self.external.c.memory.set(this.getCharFunc(), getCharFuncA);
        self.external.c.memory.set(this.data(), dataA);
        self.external.c.memory.set(this.charBuf(), -1);
    }

    fn PSTokenizer_getChar(&mut self, this: Ptr<PSTokenizer>) -> i32 {
        let mut c: i32 = 0;
        if self.external.c.memory.get(this.charBuf()) < 0 {
            let value = self.call_1(self.external.c.memory.get(this.getCharFunc()), self.external.c.memory.get(this.data()));
            self.external.c.memory.set(this.charBuf(), value);
        }
        c = self.external.c.memory.get(this.charBuf());
        self.external.c.memory.set(this.charBuf(), -1);
        c
    }

    fn PSTokenizer_lookChar(&mut self, this: Ptr<PSTokenizer>) -> i32 {
        if self.external.c.memory.get(this.charBuf()) < 0 {
            let value = self.call_1(self.external.c.memory.get(this.getCharFunc()), self.external.c.memory.get(this.data()));
            self.external.c.memory.set(this.charBuf(), value);
        }
        self.external.c.memory.get(this.charBuf())
    }

    pub(crate) fn PSTokenizer_drop(&mut self, this: Ptr<PSTokenizer>) {

    }
}
