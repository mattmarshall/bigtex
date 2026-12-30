//! From `GString`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GString_init_2(&mut self, this: Ptr<GString>, sA: Ptr<i8>) {
        let n: i32 = self.external.c.memory.strlen(sA) as i32;
        self.external.c.memory.set(this.s(), Ptr::null());
        let value = n;
        self.external.c.memory.set(this.length(), value);
        self.GString_resize(this, value);
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).cast::<Void>(), sA.cast::<Void>(), (n + 1) as u64);
    }

    pub(crate) fn GString_drop(&mut self, this: Ptr<GString>) {
        self.external.c.memory.free(self.external.c.memory.get(this.s()).cast::<Void>());
    }

    pub(crate) fn GString_new_2(&mut self, sA: Ptr<i8>) -> Ptr<GString> {
        let made: Ptr<GString> = self.external.c.memory.malloc(16).cast::<GString>();
        self.GString_init_2(made, sA);
        made
    }

    fn GString_resize(&mut self, this: Ptr<GString>, length1: i32) {
        let mut s1: Ptr<i8> = Ptr::null();
        if length1 < 0 {
            self.gMemError(c!(b"GString::resize() with negative length"));
        }
        if self.external.c.memory.get(this.s()).is_null() {
            let value = (self.c_size(length1) as u64).wrapping_mul(1);
            let value_2 = self.external.c.memory.malloc(value).cast::<i8>();
            self.external.c.memory.set(this.s(), value_2);
        } else if self.c_size(length1) != self.c_size(self.external.c.memory.get(this.length())) {
            let value_3 = (self.c_size(length1) as u64).wrapping_mul(1);
            s1 = self.external.c.memory.malloc(value_3).cast::<i8>();
            if length1 < self.external.c.memory.get(this.length()) {
                self.external.c.memory.memcpy(s1.cast::<Void>(), self.external.c.memory.get(this.s()).cast::<Void>(), length1 as u64);
                self.external.c.memory.set(s1.at(length1), b'\0' as i8);
            } else {
                self.external.c.memory.memcpy(s1.cast::<Void>(), self.external.c.memory.get(this.s()).cast::<Void>(), (self.external.c.memory.get(this.length()) + 1) as u64);
            }
            self.external.c.memory.free(self.external.c.memory.get(this.s()).cast::<Void>());
            self.external.c.memory.set(this.s(), s1);
        }
    }

    fn c_size(&mut self, len: i32) -> i32 {
        let mut delta: i32 = 0;
        delta = 8;
        while delta < len && delta < 1048576 {
            delta <<= 1;
        }
        if len > 2147483647 - delta {
            self.gMemError(c!(b"Integer overflow in GString::size()"));
        }
        len + delta & !(delta - 1)
    }

    pub(crate) fn GString_new(&mut self) -> Ptr<GString> {
        let made: Ptr<GString> = self.external.c.memory.malloc(16).cast::<GString>();
        self.GString_init(made);
        made
    }

    pub(crate) fn GString_append(&mut self, this: Ptr<GString>, c: i8) -> Ptr<GString> {
        if self.external.c.memory.get(this.length()) > 2147483646 {
            self.gMemError(c!(b"Integer overflow in GString::append()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + 1);
        let old = self.external.c.memory.get(this.length());
        self.external.c.memory.set(this.length(), old + 1);
        self.external.c.memory.set(self.external.c.memory.get(this.s()).at(old), c);
        self.external.c.memory.set(self.external.c.memory.get(this.s()).at(self.external.c.memory.get(this.length())), b'\0' as i8);
        this
    }

    pub(crate) fn GString_formatv(&mut self, fmt: Ptr<i8>, argList: &[Argument]) -> Ptr<GString> {
        let mut s: Ptr<GString> = Ptr::null();
        s = self.GString_new();
        self.GString_appendfv(s, fmt, argList);
        s
    }

    pub(crate) fn GString_appendf(&mut self, this: Ptr<GString>, fmt: Ptr<i8>, arguments: &[Argument]) -> Ptr<GString> {
        self.GString_appendfv(this, fmt, arguments);
        this
    }

    pub(crate) fn GString_del(&mut self, this: Ptr<GString>, i: i32, mut n: i32) -> Ptr<GString> {
        let mut j: i32 = 0;
        if i >= 0 && n > 0 && i <= 2147483647 - n {
            if i + n > self.external.c.memory.get(this.length()) {
                n = self.external.c.memory.get(this.length()) - i;
            }
            j = i;
            while j <= self.external.c.memory.get(this.length()) - n {
                self.external.c.memory.set(self.external.c.memory.get(this.s()).at(j), self.external.c.memory.get(self.external.c.memory.get(this.s()).at(j + n)));
                j += 1;
            }
            let value = self.external.c.memory.get(this.length()) - n;
            self.external.c.memory.set(this.length(), value);
            self.GString_resize(this, value);
        }
        this
    }

    pub(crate) fn GString_clear(&mut self, this: Ptr<GString>) -> Ptr<GString> {
        self.external.c.memory.set(this.length(), 0);
        self.external.c.memory.set(self.external.c.memory.get(this.s()), b'\0' as i8);
        self.GString_resize(this, 0);
        this
    }

    pub(crate) fn GString_append_3(&mut self, this: Ptr<GString>, str: Ptr<i8>) -> Ptr<GString> {
        let n: i32 = self.external.c.memory.strlen(str) as i32;
        if self.external.c.memory.get(this.length()) > 2147483647 - n {
            self.gMemError(c!(b"Integer overflow in GString::append()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + n);
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).at(self.external.c.memory.get(this.length())).cast::<Void>(), str.cast::<Void>(), (n + 1) as u64);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + n);
        this
    }

    pub(crate) fn GString_lowerCase(&mut self, this: Ptr<GString>) -> Ptr<GString> {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.length()) {
            if self.external.c.memory.isupper(self.external.c.memory.get(self.external.c.memory.get(this.s()).at(i)) as i32 & 255) != 0 {
                let value = self.external.c.memory.tolower(self.external.c.memory.get(self.external.c.memory.get(this.s()).at(i)) as i32 & 255) as i8;
                self.external.c.memory.set(self.external.c.memory.get(this.s()).at(i), value);
            }
            i += 1;
        }
        this
    }

    pub(crate) fn GString_upperCase(&mut self, this: Ptr<GString>) -> Ptr<GString> {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.length()) {
            if self.external.c.memory.islower(self.external.c.memory.get(self.external.c.memory.get(this.s()).at(i)) as i32 & 255) != 0 {
                let value = self.external.c.memory.toupper(self.external.c.memory.get(self.external.c.memory.get(this.s()).at(i)) as i32 & 255) as i8;
                self.external.c.memory.set(self.external.c.memory.get(this.s()).at(i), value);
            }
            i += 1;
        }
        this
    }

    pub(crate) fn GString_cmp(&mut self, this: Ptr<GString>, str: Ptr<GString>) -> i32 {
        let mut n1: i32 = 0;
        let mut n2: i32 = 0;
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut p1: Ptr<i8> = Ptr::null();
        let mut p2: Ptr<i8> = Ptr::null();
        n1 = self.external.c.memory.get(this.length());
        n2 = self.external.c.memory.get(str.length());
        i = 0;
        p1 = self.external.c.memory.get(this.s());
        p2 = self.external.c.memory.get(str.s());
        while i < n1 && i < n2 {
            x = (self.external.c.memory.get(p1) as i32 & 255) - (self.external.c.memory.get(p2) as i32 & 255);
            if x != 0 {
                return x;
            }
            i += 1;
            p1 = p1.at(1);
            p2 = p2.at(1);
        }
        n1 - n2
    }

    pub(crate) fn GString_new_5(&mut self, str: Ptr<GString>) -> Ptr<GString> {
        let made: Ptr<GString> = self.external.c.memory.malloc(16).cast::<GString>();
        self.GString_init_5(made, str);
        made
    }

    pub(crate) fn GString_new_3(&mut self, sA: Ptr<i8>, lengthA: i32) -> Ptr<GString> {
        let made: Ptr<GString> = self.external.c.memory.malloc(16).cast::<GString>();
        self.GString_init_3(made, sA, lengthA);
        made
    }

    pub(crate) fn GString_append_4(&mut self, this: Ptr<GString>, str: Ptr<i8>, lengthA: i32) -> Ptr<GString> {
        if lengthA < 0 || self.external.c.memory.get(this.length()) > 2147483647 - lengthA {
            self.gMemError(c!(b"Integer overflow in GString::append()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + lengthA);
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).at(self.external.c.memory.get(this.length())).cast::<Void>(), str.cast::<Void>(), lengthA as u64);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + lengthA);
        self.external.c.memory.set(self.external.c.memory.get(this.s()).at(self.external.c.memory.get(this.length())), b'\0' as i8);
        this
    }

    fn GString_init(&mut self, this: Ptr<GString>) {
        self.external.c.memory.set(this.s(), Ptr::null());
        self.external.c.memory.set(this.length(), 0);
        self.GString_resize(this, 0);
        self.external.c.memory.set(self.external.c.memory.get(this.s()), b'\0' as i8);
    }

    fn GString_appendfv(&mut self, this: Ptr<GString>, fmt: Ptr<i8>, mut argList: &[Argument]) -> Ptr<GString> {
        let frame = self.external.c.memory.enter();
        let arg = self.external.c.memory.local::<GStringFormatArg>(1);
        let buf = self.external.c.memory.local::<i8>(65);
        let len = self.external.c.memory.local::<i32>(1);
        let str = self.external.c.memory.local::<Ptr<i8>>(1);
        let mut args: Ptr<GStringFormatArg> = Ptr::null();
        let mut argsLen: i32 = 0;
        let mut argsSize: i32 = 0;
        let mut idx: i32 = 0;
        let mut width: i32 = 0;
        let mut prec: i32 = 0;
        let mut reverseAlign: i32 = 0;
        let mut zeroFill: i32 = 0;
        let mut ft: u32 = 0;
        let mut i: i32 = 0;
        let mut p0: Ptr<i8> = Ptr::null();
        let mut p1: Ptr<i8> = Ptr::null();
        argsLen = 0;
        argsSize = 8;
        args = self.gmallocn(argsSize, 8).cast::<GStringFormatArg>();
        p0 = fmt;
        while self.external.c.memory.get(p0) != 0 {
            if self.external.c.memory.get(p0) as i32 == b'{' as i32 {
                p0 = p0.at(1);
                if self.external.c.memory.get(p0) as i32 == b'{' as i32 {
                    p0 = p0.at(1);
                    self.GString_append(this, b'{' as i8);
                } else {
                    if !(self.external.c.memory.get(p0) as i32 >= b'0' as i32 && (self.external.c.memory.get(p0) as i32) <= b'9' as i32) {
                        break;
                    }
                    idx = self.external.c.memory.get(p0) as i32 - b'0' as i32;
                    p0 = p0.at(1);
                    while self.external.c.memory.get(p0) as i32 >= b'0' as i32 && (self.external.c.memory.get(p0) as i32) <= b'9' as i32 {
                        idx = 10 * idx + (self.external.c.memory.get(p0) as i32 - b'0' as i32);
                        p0 = p0.at(1);
                    }
                    if self.external.c.memory.get(p0) as i32 != b':' as i32 {
                        break;
                    }
                    p0 = p0.at(1);
                    if self.external.c.memory.get(p0) as i32 == b'-' as i32 {
                        reverseAlign = 1;
                        p0 = p0.at(1);
                    } else {
                        reverseAlign = 0;
                    }
                    width = 0;
                    zeroFill = i32::from(self.external.c.memory.get(p0) as i32 == b'0' as i32);
                    while self.external.c.memory.get(p0) as i32 >= b'0' as i32 && (self.external.c.memory.get(p0) as i32) <= b'9' as i32 {
                        width = 10 * width + (self.external.c.memory.get(p0) as i32 - b'0' as i32);
                        p0 = p0.at(1);
                    }
                    if width < 0 {
                        width = 0;
                    }
                    if self.external.c.memory.get(p0) as i32 == b'.' as i32 {
                        p0 = p0.at(1);
                        prec = 0;
                        while self.external.c.memory.get(p0) as i32 >= b'0' as i32 && (self.external.c.memory.get(p0) as i32) <= b'9' as i32 {
                            prec = 10 * prec + (self.external.c.memory.get(p0) as i32 - b'0' as i32);
                            p0 = p0.at(1);
                        }
                    } else {
                        prec = 0;
                    }
                    ft = 0;
                    'repeat: while !self.external.c.memory.get(self.external.c.formatStrings.at(ft)).is_null() {
                        let value = self.external.c.memory.strlen(self.external.c.memory.get(self.external.c.formatStrings.at(ft)));
                        if self.external.c.memory.strncmp(p0, self.external.c.memory.get(self.external.c.formatStrings.at(ft)), value) == 0 {
                            break 'repeat;
                        }
                        ft = (ft as i32 + 1) as u32;
                    }
                    if self.external.c.memory.get(self.external.c.formatStrings.at(ft)).is_null() {
                        break;
                    }
                    let value_2 = self.external.c.memory.strlen(self.external.c.memory.get(self.external.c.formatStrings.at(ft)));
                    p0 = p0.at(value_2);
                    if self.external.c.memory.get(p0) as i32 != b'}' as i32 {
                        break;
                    }
                    p0 = p0.at(1);
                    if idx > argsLen {
                        break;
                    }
                    if idx == argsLen {
                        if argsLen == argsSize {
                            argsSize *= 2;
                            args = self.greallocn(args.cast::<Void>(), argsSize, 8).cast::<GStringFormatArg>();
                        }
                        match ft as i32 {
                            0 | 1 | 2 | 3 | 29 => {
                                let value_3 = next_argument(&mut argList).number() as i32;
                                self.external.c.memory.set(args.at(argsLen).i(), value_3);
                            }
                            4 | 5 | 6 | 7 => {
                                let value_4 = next_argument(&mut argList).number() as u32;
                                self.external.c.memory.set(args.at(argsLen).ui(), value_4);
                            }
                            8 | 9 | 10 | 11 => {
                                let value_5 = next_argument(&mut argList).number() as i64;
                                self.external.c.memory.set(args.at(argsLen).l(), value_5);
                            }
                            12 | 13 | 14 | 15 => {
                                let value_6 = next_argument(&mut argList).number() as u64;
                                self.external.c.memory.set(args.at(argsLen).ul(), value_6);
                            }
                            16 | 17 | 18 | 19 => {
                                let value_7 = next_argument(&mut argList).number() as i64;
                                self.external.c.memory.set(args.at(argsLen).ll(), value_7);
                            }
                            20 | 21 | 22 | 23 => {
                                let value_8 = next_argument(&mut argList).number() as u64;
                                self.external.c.memory.set(args.at(argsLen).ull(), value_8);
                            }
                            24 | 25 => {
                                let value_9 = next_argument(&mut argList).real();
                                self.external.c.memory.set(args.at(argsLen).f(), value_9);
                            }
                            26 => {
                                let value_10 = next_argument(&mut argList).number() as i32 as i8;
                                self.external.c.memory.set(args.at(argsLen).c(), value_10);
                            }
                            27 => {
                                let value_11 = next_argument(&mut argList).pointer().cast::<i8>();
                                self.external.c.memory.set(args.at(argsLen).s(), value_11);
                            }
                            28 => {
                                let value_12 = next_argument(&mut argList).pointer().cast::<GString>();
                                self.external.c.memory.set(args.at(argsLen).gs(), value_12);
                            }
                            _ => {}
                        }
                        argsLen += 1;
                    }
                    self.external.c.memory.copy(arg, args.at(idx));
                    match ft as i32 {
                        0 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.i()) as i64, buf, 65, zeroFill, width, 10, str, len);
                        }
                        1 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.i()) as i64, buf, 65, zeroFill, width, 16, str, len);
                        }
                        2 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.i()) as i64, buf, 65, zeroFill, width, 8, str, len);
                        }
                        3 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.i()) as i64, buf, 65, zeroFill, width, 2, str, len);
                        }
                        4 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ui()) as u64, buf, 65, zeroFill, width, 10, str, len);
                        }
                        5 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ui()) as u64, buf, 65, zeroFill, width, 16, str, len);
                        }
                        6 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ui()) as u64, buf, 65, zeroFill, width, 8, str, len);
                        }
                        7 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ui()) as u64, buf, 65, zeroFill, width, 2, str, len);
                        }
                        8 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.l()), buf, 65, zeroFill, width, 10, str, len);
                        }
                        9 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.l()), buf, 65, zeroFill, width, 16, str, len);
                        }
                        10 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.l()), buf, 65, zeroFill, width, 8, str, len);
                        }
                        11 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.l()), buf, 65, zeroFill, width, 2, str, len);
                        }
                        12 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ul()), buf, 65, zeroFill, width, 10, str, len);
                        }
                        13 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ul()), buf, 65, zeroFill, width, 16, str, len);
                        }
                        14 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ul()), buf, 65, zeroFill, width, 8, str, len);
                        }
                        15 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ul()), buf, 65, zeroFill, width, 2, str, len);
                        }
                        16 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.ll()), buf, 65, zeroFill, width, 10, str, len);
                        }
                        17 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.ll()), buf, 65, zeroFill, width, 16, str, len);
                        }
                        18 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.ll()), buf, 65, zeroFill, width, 8, str, len);
                        }
                        19 => {
                            self.GString_formatInt(self.external.c.memory.get(arg.ll()), buf, 65, zeroFill, width, 2, str, len);
                        }
                        20 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ull()), buf, 65, zeroFill, width, 10, str, len);
                        }
                        21 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ull()), buf, 65, zeroFill, width, 16, str, len);
                        }
                        22 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ull()), buf, 65, zeroFill, width, 8, str, len);
                        }
                        23 => {
                            self.GString_formatUInt(self.external.c.memory.get(arg.ull()), buf, 65, zeroFill, width, 2, str, len);
                        }
                        24 => {
                            self.GString_formatDouble(self.external.c.memory.get(arg.f()), buf, 65, prec, 0, str, len);
                        }
                        25 => {
                            self.GString_formatDouble(self.external.c.memory.get(arg.f()), buf, 65, prec, 1, str, len);
                        }
                        26 => {
                            self.external.c.memory.set(buf, self.external.c.memory.get(arg.c()));
                            self.external.c.memory.set(str, buf);
                            self.external.c.memory.set(len, 1);
                            reverseAlign = i32::from(reverseAlign == 0);
                        }
                        27 => {
                            if !self.external.c.memory.get(arg.s()).is_null() {
                                self.external.c.memory.set(str, self.external.c.memory.get(arg.s()));
                                let value_13 = self.external.c.memory.strlen(self.external.c.memory.get(str)) as i32;
                                self.external.c.memory.set(len, value_13);
                            } else {
                                self.external.c.memory.set(str, c!(b"(null)"));
                                self.external.c.memory.set(len, 6);
                            }
                            reverseAlign = i32::from(reverseAlign == 0);
                        }
                        28 => {
                            if !self.external.c.memory.get(arg.gs()).is_null() {
                                let value_14 = self.GString_getCString(self.external.c.memory.get(arg.gs()));
                                self.external.c.memory.set(str, value_14);
                                let value_15 = self.GString_getLength(self.external.c.memory.get(arg.gs()));
                                self.external.c.memory.set(len, value_15);
                            } else {
                                self.external.c.memory.set(str, c!(b"(null)"));
                                self.external.c.memory.set(len, 6);
                            }
                            reverseAlign = i32::from(reverseAlign == 0);
                        }
                        29 => {
                            self.external.c.memory.set(str, buf);
                            self.external.c.memory.set(len, 0);
                            width = self.external.c.memory.get(arg.i());
                        }
                        _ => {}
                    }
                    if reverseAlign == 0 && self.external.c.memory.get(len) < width {
                        i = self.external.c.memory.get(len);
                        while i < width {
                            self.GString_append(this, b' ' as i8);
                            i += 1;
                        }
                    }
                    self.GString_append_4(this, self.external.c.memory.get(str), self.external.c.memory.get(len));
                    if reverseAlign != 0 && self.external.c.memory.get(len) < width {
                        i = self.external.c.memory.get(len);
                        while i < width {
                            self.GString_append(this, b' ' as i8);
                            i += 1;
                        }
                    }
                }
            } else if self.external.c.memory.get(p0) as i32 == b'}' as i32 {
                p0 = p0.at(1);
                if self.external.c.memory.get(p0) as i32 == b'}' as i32 {
                    p0 = p0.at(1);
                }
                self.GString_append(this, b'}' as i8);
            } else {
                p1 = p0.at(1);
                while self.external.c.memory.get(p1) != 0 && self.external.c.memory.get(p1) as i32 != b'{' as i32 && self.external.c.memory.get(p1) as i32 != b'}' as i32 {
                    p1 = p1.at(1);
                }
                self.GString_append_4(this, p0, p1.since(p0) as i32);
                p0 = p1;
            }
        }
        self.gfree(args.cast::<Void>());
        let result = this;
        self.external.c.memory.leave(frame);
        result
    }

    fn GString_init_5(&mut self, this: Ptr<GString>, str: Ptr<GString>) {
        self.external.c.memory.set(this.s(), Ptr::null());
        let value = self.GString_getLength(str);
        self.external.c.memory.set(this.length(), value);
        self.GString_resize(this, value);
        let value_2 = self.GString_getCString(str).cast::<Void>();
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).cast::<Void>(), value_2, (self.external.c.memory.get(this.length()) + 1) as u64);
    }

    fn GString_init_3(&mut self, this: Ptr<GString>, sA: Ptr<i8>, lengthA: i32) {
        self.external.c.memory.set(this.s(), Ptr::null());
        let value = lengthA;
        self.external.c.memory.set(this.length(), value);
        self.GString_resize(this, value);
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).cast::<Void>(), sA.cast::<Void>(), (self.external.c.memory.get(this.length()) as u64).wrapping_mul(1));
        self.external.c.memory.set(self.external.c.memory.get(this.s()).at(self.external.c.memory.get(this.length())), b'\0' as i8);
    }

    fn GString_formatInt(&mut self, mut x: i64, buf: Ptr<i8>, bufSize: i32, zeroFill: i32, width: i32, base: i32, p: Ptr<Ptr<i8>>, len: Ptr<i32>) {
        let mut neg: i32 = 0;
        let mut start: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = bufSize;
        neg = i32::from(x < 0);
        if neg != 0 {
            x = -x;
        }
        start = if neg != 0 { 1 } else { 0 };
        if x == 0 {
            i -= 1;
            self.external.c.memory.set(buf.at(i), b'0' as i8);
        } else {
            while i > start && x != 0 {
                i -= 1;
                self.external.c.memory.set(buf.at(i), self.external.c.memory.get(self.external.c.GString_formatInt_vals.at(x % base as i64)));
                x /= base as i64;
            }
        }
        if zeroFill != 0 {
            j = bufSize - i;
            while i > start && j < width - start {
                i -= 1;
                self.external.c.memory.set(buf.at(i), b'0' as i8);
                j += 1;
            }
        }
        if neg != 0 {
            i -= 1;
            self.external.c.memory.set(buf.at(i), b'-' as i8);
        }
        self.external.c.memory.set(p, buf.at(i));
        self.external.c.memory.set(len, bufSize - i);
    }

    fn GString_formatUInt(&mut self, mut x: u64, buf: Ptr<i8>, bufSize: i32, zeroFill: i32, width: i32, base: i32, p: Ptr<Ptr<i8>>, len: Ptr<i32>) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = bufSize;
        if x == 0 {
            i -= 1;
            self.external.c.memory.set(buf.at(i), b'0' as i8);
        } else {
            while i > 0 && x != 0 {
                i -= 1;
                self.external.c.memory.set(buf.at(i), self.external.c.memory.get(self.external.c.GString_formatUInt_vals.at(x % base as u64)));
                x /= base as u64;
            }
        }
        if zeroFill != 0 {
            j = bufSize - i;
            while i > 0 && j < width {
                i -= 1;
                self.external.c.memory.set(buf.at(i), b'0' as i8);
                j += 1;
            }
        }
        self.external.c.memory.set(p, buf.at(i));
        self.external.c.memory.set(len, bufSize - i);
    }

    fn GString_formatDouble(&mut self, mut x: f64, buf: Ptr<i8>, bufSize: i32, prec: i32, trim: i32, p: Ptr<Ptr<i8>>, len: Ptr<i32>) {
        let mut neg: i32 = 0;
        let mut started: i32 = 0;
        let mut x2: f64 = 0.0;
        let mut d: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        neg = i32::from(x < 0.0);
        if neg != 0 {
            x = -x;
        }
        x = (x * 10.0_f64.powf(prec as f64) + 0.5).floor();
        i = bufSize;
        started = i32::from(trim == 0);
        j = 0;
        while j < prec && i > 1 {
            x2 = (0.10000000000000001 * (x + 0.5)).floor();
            d = (x - 10.0 * x2 + 0.5).floor() as i32;
            if started != 0 || d != 0 {
                i -= 1;
                self.external.c.memory.set(buf.at(i), (b'0' as i32 + d) as i8);
                started = 1;
            }
            x = x2;
            j += 1;
        }
        if i > 1 && started != 0 {
            i -= 1;
            self.external.c.memory.set(buf.at(i), b'.' as i8);
        }
        if i > 1 {
            loop {
                x2 = (0.10000000000000001 * (x + 0.5)).floor();
                d = (x - 10.0 * x2 + 0.5).floor() as i32;
                i -= 1;
                self.external.c.memory.set(buf.at(i), (b'0' as i32 + d) as i8);
                x = x2;
                if !(i > 1 && x != 0.0) {
                    break;
                }
            }
        }
        if neg != 0 {
            i -= 1;
            self.external.c.memory.set(buf.at(i), b'-' as i8);
        }
        self.external.c.memory.set(p, buf.at(i));
        self.external.c.memory.set(len, bufSize - i);
    }

    pub(crate) fn GString_cmp_2(&mut self, this: Ptr<GString>, sA: Ptr<i8>) -> i32 {
        let mut n1: i32 = 0;
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut p1: Ptr<i8> = Ptr::null();
        let mut p2: Ptr<i8> = Ptr::null();
        n1 = self.external.c.memory.get(this.length());
        i = 0;
        p1 = self.external.c.memory.get(this.s());
        p2 = sA;
        while i < n1 && self.external.c.memory.get(p2) != 0 {
            x = (self.external.c.memory.get(p1) as i32 & 255) - (self.external.c.memory.get(p2) as i32 & 255);
            if x != 0 {
                return x;
            }
            i += 1;
            p1 = p1.at(1);
            p2 = p2.at(1);
        }
        if i < n1 {
            return 1;
        }
        if self.external.c.memory.get(p2) != 0 {
            return -1;
        }
        0
    }

    pub(crate) fn GString_append_2(&mut self, this: Ptr<GString>, str: Ptr<GString>) -> Ptr<GString> {
        let n: i32 = self.GString_getLength(str);
        if self.external.c.memory.get(this.length()) > 2147483647 - n {
            self.gMemError(c!(b"Integer overflow in GString::append()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + n);
        let value = self.GString_getCString(str).cast::<Void>();
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).at(self.external.c.memory.get(this.length())).cast::<Void>(), value, (n + 1) as u64);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + n);
        this
    }

    pub(crate) fn GString_insert_3(&mut self, this: Ptr<GString>, i: i32, str: Ptr<i8>) -> Ptr<GString> {
        let n: i32 = self.external.c.memory.strlen(str) as i32;
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.length()) > 2147483647 - n {
            self.gMemError(c!(b"Integer overflow in GString::insert()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + n);
        j = self.external.c.memory.get(this.length());
        while j >= i {
            self.external.c.memory.set(self.external.c.memory.get(this.s()).at(j + n), self.external.c.memory.get(self.external.c.memory.get(this.s()).at(j)));
            j -= 1;
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).at(i).cast::<Void>(), str.cast::<Void>(), n as u64);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + n);
        this
    }

    pub(crate) fn GString_insert_2(&mut self, this: Ptr<GString>, i: i32, str: Ptr<GString>) -> Ptr<GString> {
        let n: i32 = self.GString_getLength(str);
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.length()) > 2147483647 - n {
            self.gMemError(c!(b"Integer overflow in GString::insert()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + n);
        j = self.external.c.memory.get(this.length());
        while j >= i {
            self.external.c.memory.set(self.external.c.memory.get(this.s()).at(j + n), self.external.c.memory.get(self.external.c.memory.get(this.s()).at(j)));
            j -= 1;
        }
        let value = self.GString_getCString(str).cast::<Void>();
        self.external.c.memory.memcpy(self.external.c.memory.get(this.s()).at(i).cast::<Void>(), value, n as u64);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + n);
        this
    }

    pub(crate) fn GString_insert(&mut self, this: Ptr<GString>, i: i32, c: i8) -> Ptr<GString> {
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.length()) > 2147483646 {
            self.gMemError(c!(b"Integer overflow in GString::insert()"));
        }
        self.GString_resize(this, self.external.c.memory.get(this.length()) + 1);
        j = self.external.c.memory.get(this.length()) + 1;
        while j > i {
            self.external.c.memory.set(self.external.c.memory.get(this.s()).at(j), self.external.c.memory.get(self.external.c.memory.get(this.s()).at(j - 1)));
            j -= 1;
        }
        self.external.c.memory.set(self.external.c.memory.get(this.s()).at(i), c);
        self.external.c.memory.set(this.length(), self.external.c.memory.get(this.length()) + 1);
        this
    }

    pub(crate) fn GString_format(&mut self, fmt: Ptr<i8>, arguments: &[Argument]) -> Ptr<GString> {
        let mut s: Ptr<GString> = Ptr::null();
        s = self.GString_new();
        self.GString_appendfv(s, fmt, arguments);
        s
    }

    pub(crate) fn GString_cmpN_2(&mut self, this: Ptr<GString>, sA: Ptr<i8>, n: i32) -> i32 {
        let mut n1: i32 = 0;
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut p1: Ptr<i8> = Ptr::null();
        let mut p2: Ptr<i8> = Ptr::null();
        n1 = self.external.c.memory.get(this.length());
        i = 0;
        p1 = self.external.c.memory.get(this.s());
        p2 = sA;
        while i < n1 && self.external.c.memory.get(p2) != 0 && i < n {
            x = (self.external.c.memory.get(p1) as i32 & 255) - (self.external.c.memory.get(p2) as i32 & 255);
            if x != 0 {
                return x;
            }
            i += 1;
            p1 = p1.at(1);
            p2 = p2.at(1);
        }
        if i == n {
            return 0;
        }
        if i < n1 {
            return 1;
        }
        if self.external.c.memory.get(p2) != 0 {
            return -1;
        }
        0
    }
}
