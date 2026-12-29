//! From `Error`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn c_error(&mut self, category: u32, pos: i64, msg: Ptr<i8>, arguments: &[Argument]) {
        let mut s: Ptr<GString> = Ptr::null();
        let mut sanitized: Ptr<GString> = Ptr::null();
        let mut c: i8 = 0;
        let mut i: i32 = 0;
        if self.external.c.errorCbk.is_null() && !self.external.c.globalParams.is_null() && self.GlobalParams_getErrQuiet(self.external.c.globalParams) != 0 {
            return;
        }
        s = self.GString_formatv(msg, arguments);
        sanitized = self.GString_new();
        i = 0;
        while i < self.GString_getLength(s) {
            c = self.GString_getChar(s, i);
            if c as i32 >= 32 && (c as i32) <= 126 {
                self.GString_append(sanitized, c);
            } else {
                self.GString_appendf(sanitized, c!(b"<{0:02x}>"), &[(c as i32 & 255).into()]);
            }
            i += 1;
        }
        if !self.external.c.errorCbk.is_null() {
            let value = self.GString_getCString(sanitized);
            self.call_2(self.external.c.errorCbk, self.external.c.errorCbkData, category, pos as i32, value);
        } else {
            self.external.c.memory.fflush(STDOUT);
            if pos >= 0 {
                let value_2 = self.GString_getCString(sanitized);
                self.external.c.memory.fprintf(STDERR, c!(b"\nlibxpdf: %s (%d): %s\n"), &[self.external.c.memory.get(self.external.c.errorCategoryNames.at(category)).into(), (pos as i32).into(), value_2.into()]);
            } else {
                let value_3 = self.GString_getCString(sanitized);
                self.external.c.memory.fprintf(STDERR, c!(b"\nlibxpdf: %s: %s\n"), &[self.external.c.memory.get(self.external.c.errorCategoryNames.at(category)).into(), value_3.into()]);
            }
            self.external.c.memory.fflush(STDERR);
        }
        self.GString_delete(s);
        self.GString_delete(sanitized);
    }
}
