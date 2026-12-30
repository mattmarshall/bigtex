//! From `FoFiType1`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn FoFiType1_make(&mut self, fileA: Ptr<i8>, lenA: i32) -> Ptr<FoFiType1> {
        self.FoFiType1_new(fileA, lenA, 0)
    }

    pub(crate) fn FoFiType1_getName(&mut self, this: Ptr<FoFiType1>) -> Ptr<i8> {
        if self.external.c.memory.get(this.parsed()) == 0 {
            self.FoFiType1_parse(this);
        }
        self.external.c.memory.get(this.name())
    }

    pub(crate) fn FoFiType1_getEncoding(&mut self, this: Ptr<FoFiType1>) -> Ptr<Ptr<i8>> {
        if self.external.c.memory.get(this.parsed()) == 0 {
            self.FoFiType1_parse(this);
        }
        self.external.c.memory.get(this.encoding())
    }

    pub(crate) fn FoFiType1_delete(&mut self, object: Ptr<FoFiType1>) {
        if !object.is_null() {
            self.FoFiBase_drop_virtual(object.cast::<FoFiBase>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn FoFiType1_new(&mut self, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32) -> Ptr<FoFiType1> {
        let made: Ptr<FoFiType1> = self.external.c.memory.malloc(104).cast::<FoFiType1>();
        self.FoFiType1_init(made, fileA, lenA, freeFileDataA);
        made
    }

    fn FoFiType1_parse(&mut self, this: Ptr<FoFiType1>) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let mut line: Ptr<i8> = Ptr::null();
        let mut line1: Ptr<i8> = Ptr::null();
        let mut p: Ptr<i8> = Ptr::null();
        let mut p2: Ptr<i8> = Ptr::null();
        let mut c: i8 = 0;
        let mut n: i32 = 0;
        let mut code: i32 = 0;
        let mut base: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut gotMatrix: i32 = 0;
        let mut startsWithDup: i32 = 0;
        let mut endsWithDup: i32 = 0;
        gotMatrix = 0;
        i = 1;
        line = self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>();
        while i <= 100 && !line.is_null() && (self.external.c.memory.get(this.name()).is_null() || self.external.c.memory.get(this.encoding()).is_null() || gotMatrix == 0) {
            if self.external.c.memory.get(this.name()).is_null() && line.at(9) <= self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.strncmp(line, c!(b"/FontName"), 9) == 0 {
                n = 255;
                if line.at(n) > self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) {
                    n = self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())).since(line) as i32;
                }
                self.external.c.memory.strncpy(buf, line, n as u64);
                self.external.c.memory.set(buf.at(n), b'\0' as i8);
                p = self.external.c.memory.strchr(buf.at(9), b'/' as i32);
                if !p.is_null() && {
                    p = self.external.c.memory.strtok(p.at(1), c!(b" \t\n\r"));
                    !p.is_null()
                } {
                    let value = self.copyString(p);
                    self.external.c.memory.set(this.name(), value);
                }
                line = self.FoFiType1_getNextLine(this, line);
            } else if self.external.c.memory.get(this.encoding()).is_null() && line.at(30) <= self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.strncmp(line, c!(b"/Encoding StandardEncoding def"), 30) == 0 {
                self.external.c.memory.set(this.encoding(), self.external.c.fofiType1StandardEncoding);
            } else if self.external.c.memory.get(this.encoding()).is_null() && line.at(19) <= self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.strncmp(line, c!(b"/Encoding 256 array"), 19) == 0 {
                let value_2 = self.gmallocn(256, 8).cast::<Ptr<i8>>();
                self.external.c.memory.set(this.encoding(), value_2);
                j = 0;
                while j < 256 {
                    self.external.c.memory.set(self.external.c.memory.get(this.encoding()).at(j), Ptr::null());
                    j += 1;
                }
                j = 0;
                line = self.FoFiType1_getNextLine(this, line);
                'repeat: while j < 300 && !line.is_null() && {
                    line1 = self.FoFiType1_getNextLine(this, line);
                    !line1.is_null()
                } {
                    n = line1.since(line) as i32;
                    if n > 255 {
                        n = 255;
                    }
                    self.external.c.memory.strncpy(buf, line, n as u64);
                    self.external.c.memory.set(buf.at(n), b'\0' as i8);
                    p = buf;
                    while self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 {
                        p = p.at(1);
                    }
                    endsWithDup = i32::from(self.external.c.memory.strncmp(line.at(-4), c!(b"dup\n"), 4) == 0 || self.external.c.memory.strncmp(line.at(-5), c!(b"dup\r"), 4) == 0);
                    startsWithDup = i32::from(self.external.c.memory.strncmp(p, c!(b"dup"), 3) == 0);
                    if endsWithDup != 0 || startsWithDup != 0 {
                        if startsWithDup != 0 {
                            p = p.at(3);
                        }
                        while true {
                            while self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 {
                                p = p.at(1);
                            }
                            code = 0;
                            if self.external.c.memory.get(p) as i32 == b'8' as i32 && self.external.c.memory.get(p.at(1)) as i32 == b'#' as i32 {
                                base = 8;
                                p = p.at(2);
                            } else if self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32 {
                                base = 10;
                            } else {
                                break;
                            }
                            while self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) < b'0' as i32 + base {
                                code = code * base + (self.external.c.memory.get(p) as i32 - b'0' as i32);
                                p = p.at(1);
                            }
                            while self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 {
                                p = p.at(1);
                            }
                            if self.external.c.memory.get(p) as i32 != b'/' as i32 {
                                break;
                            }
                            p = p.at(1);
                            p2 = p;
                            while self.external.c.memory.get(p2) != 0 && self.external.c.memory.get(p2) as i32 != b' ' as i32 && self.external.c.memory.get(p2) as i32 != b'\t' as i32 {
                                p2 = p2.at(1);
                            }
                            if code >= 0 && code < 256 {
                                c = self.external.c.memory.get(p2);
                                self.external.c.memory.set(p2, b'\0' as i8);
                                self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(code)).cast::<Void>());
                                let value_3 = self.copyString(p);
                                self.external.c.memory.set(self.external.c.memory.get(this.encoding()).at(code), value_3);
                                self.external.c.memory.set(p2, c);
                            }
                            p = p2;
                            while self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 {
                                p = p.at(1);
                            }
                            if self.external.c.memory.strncmp(p, c!(b"put"), 3) != 0 {
                                break;
                            }
                            p = p.at(3);
                            while self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 {
                                p = p.at(1);
                            }
                            if self.external.c.memory.strncmp(p, c!(b"dup"), 3) != 0 {
                                break;
                            }
                            p = p.at(3);
                        }
                    } else if !self.external.c.memory.strtok(buf, c!(b" \t")).is_null() && {
                        p = self.external.c.memory.strtok(Ptr::null(), c!(b" \t\n\r"));
                        !p.is_null()
                    } && self.external.c.memory.strcmp(p, c!(b"def")) == 0 {
                        break 'repeat;
                    }
                    j += 1;
                    line = line1;
                }
            } else if gotMatrix == 0 && line.at(11) <= self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.strncmp(line, c!(b"/FontMatrix"), 11) == 0 {
                n = 255;
                if line.at(11).at(n) > self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) {
                    n = self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())).since(line.at(11)) as i32;
                }
                self.external.c.memory.strncpy(buf, line.at(11), n as u64);
                self.external.c.memory.set(buf.at(n), b'\0' as i8);
                p = self.external.c.memory.strchr(buf, b'[' as i32);
                if !p.is_null() {
                    p = p.at(1);
                    p2 = self.external.c.memory.strchr(p, b']' as i32);
                    if !p2.is_null() {
                        self.external.c.memory.set(p2, b'\0' as i8);
                        j = 0;
                        'repeat_2: while j < 6 {
                            p = self.external.c.memory.strtok(if j == 0 { p } else { Ptr::null() }, c!(b" \t\n\r"));
                            if !p.is_null() {
                                let value_4 = self.external.c.memory.atof(p);
                                self.external.c.memory.set(this.fontMatrix().at(j), value_4);
                            } else {
                                break 'repeat_2;
                            }
                            j += 1;
                        }
                    }
                }
                gotMatrix = 1;
            } else {
                line = self.FoFiType1_getNextLine(this, line);
            }
            i += 1;
        }
        self.external.c.memory.set(this.parsed(), 1);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn FoFiType1_drop(&mut self, this: Ptr<FoFiType1>) {
        self.external.c.memory.set(this.cast::<FoFiBase>().class(), 44);
        let mut i: i32 = 0;
        if !self.external.c.memory.get(this.name()).is_null() {
            self.gfree(self.external.c.memory.get(this.name()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.encoding()).is_null() && self.external.c.memory.get(this.encoding()) != self.external.c.fofiType1StandardEncoding {
            i = 0;
            while i < 256 {
                self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(i)).cast::<Void>());
                i += 1;
            }
            self.gfree(self.external.c.memory.get(this.encoding()).cast::<Void>());
        }
        self.FoFiBase_drop(this.cast::<FoFiBase>());
    }

    fn FoFiType1_init(&mut self, this: Ptr<FoFiType1>, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32) {
        self.FoFiBase_init(this.cast::<FoFiBase>(), fileA, lenA, freeFileDataA);
        self.external.c.memory.set(this.cast::<FoFiBase>().class(), 44);
        self.external.c.memory.set(this.name(), Ptr::null());
        self.external.c.memory.set(this.encoding(), Ptr::null());
        self.external.c.memory.set(this.fontMatrix(), 0.001);
        self.external.c.memory.set(this.fontMatrix().at(1), 0.0);
        self.external.c.memory.set(this.fontMatrix().at(2), 0.0);
        self.external.c.memory.set(this.fontMatrix().at(3), 0.001);
        self.external.c.memory.set(this.fontMatrix().at(4), 0.0);
        self.external.c.memory.set(this.fontMatrix().at(5), 0.0);
        self.external.c.memory.set(this.parsed(), 0);
        self.FoFiType1_undoPFB(this);
    }

    fn FoFiType1_getNextLine(&mut self, this: Ptr<FoFiType1>, mut line: Ptr<i8>) -> Ptr<i8> {
        while line < self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.get(line) as i32 != b'\n' as i32 && self.external.c.memory.get(line) as i32 != b'\r' as i32 {
            line = line.at(1);
        }
        if line < self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.get(line) as i32 == b'\r' as i32 {
            line = line.at(1);
        }
        if line < self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) && self.external.c.memory.get(line) as i32 == b'\n' as i32 {
            line = line.at(1);
        }
        if line >= self.external.c.memory.get(this.cast::<FoFiBase>().file()).cast::<i8>().at(self.external.c.memory.get(this.cast::<FoFiBase>().len())) {
            return Ptr::null();
        }
        line
    }

    fn FoFiType1_undoPFB(&mut self, this: Ptr<FoFiType1>) {
        let frame = self.external.c.memory.enter();
        let ok = self.external.c.memory.local::<i32>(1);
        let mut file2: Ptr<u8> = Ptr::null();
        let mut pos1: i32 = 0;
        let mut pos2: i32 = 0;
        let mut type_: i32 = 0;
        let mut segLen: u32 = 0;
        self.external.c.memory.set(ok, 1);
        if self.FoFiBase_getU8(this.cast::<FoFiBase>(), 0, ok) != 128 || self.external.c.memory.get(ok) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        file2 = self.gmalloc(self.external.c.memory.get(this.cast::<FoFiBase>().len())).cast::<u8>();
        pos2 = 0;
        pos1 = pos2;
        while self.FoFiBase_getU8(this.cast::<FoFiBase>(), pos1, ok) == 128 && self.external.c.memory.get(ok) != 0 {
            type_ = self.FoFiBase_getU8(this.cast::<FoFiBase>(), pos1 + 1, ok);
            if type_ < 1 || type_ > 2 || self.external.c.memory.get(ok) == 0 {
                break;
            }
            segLen = self.FoFiBase_getU32LE(this.cast::<FoFiBase>(), pos1 + 2, ok);
            pos1 += 6;
            if self.external.c.memory.get(ok) == 0 || self.FoFiBase_checkRegion(this.cast::<FoFiBase>(), pos1, segLen as i32) == 0 {
                break;
            }
            self.external.c.memory.memcpy(file2.at(pos2).cast::<Void>(), self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(pos1).cast::<Void>(), segLen as u64);
            pos1 = (pos1 as u32).wrapping_add(segLen) as i32;
            pos2 = (pos2 as u32).wrapping_add(segLen) as i32;
        }
        if self.external.c.memory.get(this.cast::<FoFiBase>().freeFileData()) != 0 {
            self.gfree(self.external.c.memory.get(this.cast::<FoFiBase>().fileData()).cast::<Void>());
        }
        let value = file2;
        self.external.c.memory.set(this.cast::<FoFiBase>().fileData(), value);
        self.external.c.memory.set(this.cast::<FoFiBase>().file(), value);
        self.external.c.memory.set(this.cast::<FoFiBase>().freeFileData(), 1);
        self.external.c.memory.set(this.cast::<FoFiBase>().len(), pos2);
        self.external.c.memory.leave(frame);
    }
}
