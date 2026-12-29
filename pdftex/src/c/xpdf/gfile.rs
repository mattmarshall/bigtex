//! From `gfile`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn getHomeDir(&mut self) -> Ptr<GString> {
        let mut s: Ptr<i8> = Ptr::null();
        let mut pw: Ptr<Passwd> = Ptr::null();
        let mut ret: Ptr<GString> = Ptr::null();
        s = self.external.c.memory.getenv(c!(b"HOME"));
        if !s.is_null() {
            ret = self.GString_new_2(s);
        } else {
            s = self.external.c.memory.getenv(c!(b"USER"));
            if !s.is_null() {
                pw = self.getpwnam(s);
            } else {
                let value = self.getuid();
                pw = self.getpwuid(value);
            }
            if !pw.is_null() {
                ret = self.GString_new_2(self.external.c.memory.get(pw.pw_dir()));
            } else {
                ret = self.GString_new_2(c!(b"."));
            }
        }
        ret
    }

    pub(crate) fn appendToPath(&mut self, path: Ptr<GString>, fileName: Ptr<i8>) -> Ptr<GString> {
        let mut i: i32 = 0;
        if self.external.c.memory.strcmp(fileName, c!(b".")) == 0 {
            return path;
        }
        if self.external.c.memory.strcmp(fileName, c!(b"..")) == 0 {
            i = self.GString_getLength(path) - 2;
            'repeat: while i >= 0 {
                if self.GString_getChar(path, i) as i32 == b'/' as i32 {
                    break 'repeat;
                }
                i -= 1;
            }
            if i <= 0 {
                if self.GString_getChar(path, 0) as i32 == b'/' as i32 {
                    let value = self.GString_getLength(path) - 1;
                    self.GString_del(path, 1, value);
                } else {
                    self.GString_clear(path);
                    self.GString_append_3(path, c!(b".."));
                }
            } else {
                let value_2 = self.GString_getLength(path) - i;
                self.GString_del(path, i, value_2);
            }
            return path;
        }
        if self.GString_getLength(path) > 0 && {
            let value_3 = self.GString_getLength(path) - 1;
            self.GString_getChar(path, value_3) as i32 != b'/' as i32
        } {
            self.GString_append(path, b'/' as i8);
        }
        self.GString_append_3(path, fileName);
        path
    }

    pub(crate) fn gfseek(&mut self, f: Ptr<IoFile>, offset: i64, whence: i32) -> i32 {
        self.external.c.memory.fseeko(f, offset, whence)
    }

    pub(crate) fn grabPath(&mut self, fileName: Ptr<i8>) -> Ptr<GString> {
        let mut p: Ptr<i8> = Ptr::null();
        p = self.external.c.memory.strrchr(fileName, b'/' as i32);
        if !p.is_null() {
            return self.GString_new_3(fileName, p.since(fileName) as i32);
        }
        self.GString_new()
    }

    pub(crate) fn makePathAbsolute(&mut self, path: Ptr<GString>) -> Ptr<GString> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(4097);
        let mut pw: Ptr<Passwd> = Ptr::null();
        let mut s: Ptr<GString> = Ptr::null();
        let mut p1: Ptr<i8> = Ptr::null();
        let mut p2: Ptr<i8> = Ptr::null();
        let mut n: i32 = 0;
        if self.GString_getChar(path, 0) as i32 == b'~' as i32 {
            if self.GString_getChar(path, 1) as i32 == b'/' as i32 || self.GString_getLength(path) == 1 {
                self.GString_del(path, 0, 1);
                s = self.getHomeDir();
                self.GString_insert_2(path, 0, s);
                self.GString_delete(s);
            } else {
                let value = self.GString_getCString(path);
                p1 = value.at(1);
                p2 = p1;
                while self.external.c.memory.get(p2) != 0 && self.external.c.memory.get(p2) as i32 != b'/' as i32 {
                    p2 = p2.at(1);
                }
                n = p2.since(p1) as i32;
                if n > 4096 {
                    n = 4096;
                }
                self.external.c.memory.strncpy(buf, p1, n as u64);
                self.external.c.memory.set(buf.at(n), b'\0' as i8);
                pw = self.getpwnam(buf);
                if !pw.is_null() {
                    self.GString_del(path, 0, (p2.since(p1) + 1) as i32);
                    self.GString_insert_3(path, 0, self.external.c.memory.get(pw.pw_dir()));
                }
            }
        } else {
            let value_2 = self.GString_getCString(path);
            if self.isAbsolutePath(value_2) == 0 {
                if !self.external.c.memory.getcwd(buf, 4097).is_null() {
                    self.GString_insert(path, 0, b'/' as i8);
                    self.GString_insert_3(path, 0, buf);
                }
            }
        }
        let result = path;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn gftell(&mut self, f: Ptr<IoFile>) -> i64 {
        self.external.c.memory.ftello(f)
    }

    pub(crate) fn openFile(&mut self, path: Ptr<i8>, mode: Ptr<i8>) -> Ptr<IoFile> {
        self.external.c.memory.fopen(path, mode)
    }

    pub(crate) fn getLine(&mut self, buf: Ptr<i8>, size: i32, f: Ptr<IoFile>) -> Ptr<i8> {
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        i = 0;
        while i < size - 1 {
            c = self.external.c.memory.fgetc(f);
            if c == -1 {
                break;
            }
            let old = i;
            i += 1;
            self.external.c.memory.set(buf.at(old), c as i8);
            if c == b'\n' as i32 {
                break;
            }
            if c == b'\r' as i32 {
                c = self.external.c.memory.fgetc(f);
                if c == b'\n' as i32 && i < size - 1 {
                    let old_2 = i;
                    i += 1;
                    self.external.c.memory.set(buf.at(old_2), c as i8);
                } else if c != -1 {
                    self.external.c.memory.ungetc(c, f);
                }
                break;
            }
        }
        self.external.c.memory.set(buf.at(i), b'\0' as i8);
        if i == 0 {
            return Ptr::null();
        }
        buf
    }

    fn isAbsolutePath(&mut self, path: Ptr<i8>) -> i32 {
        i32::from(self.external.c.memory.get(path) as i32 == b'/' as i32)
    }
}
