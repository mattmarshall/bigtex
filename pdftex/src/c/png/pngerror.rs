//! From `pngerror`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_error(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) -> ! {
        if !png_ptr.is_null() && !self.external.c.memory.get(png_ptr.error_fn()).is_null() {
            self.call_9(self.external.c.memory.get(png_ptr.error_fn()), png_ptr.cast::<Void>().cast::<PngStructDef>(), error_message);
        }
        self.png_default_error(png_ptr, error_message);
    }

    pub(crate) fn png_safecat(&mut self, buffer: Ptr<i8>, bufsize: u64, mut pos: u64, mut string: Ptr<i8>) -> u64 {
        if !buffer.is_null() && pos < bufsize {
            if !string.is_null() {
                while self.external.c.memory.get(string) as i32 != b'\0' as i32 && pos < bufsize.wrapping_sub(1) {
                    let old = string;
                    string = old.at(1);
                    let old_2 = pos;
                    pos = old_2.wrapping_add(1);
                    self.external.c.memory.set(buffer.at(old_2), self.external.c.memory.get(old));
                }
            }
            self.external.c.memory.set(buffer.at(pos), b'\0' as i8);
        }
        pos
    }

    pub(crate) fn png_format_number(&mut self, start: Ptr<i8>, mut end: Ptr<i8>, format: i32, mut number: u64) -> Ptr<i8> {
        let mut count: i32 = 0;
        let mut mincount: i32 = 1;
        let mut output: i32 = 0;
        end = end.at(-1);
        self.external.c.memory.set(end, b'\0' as i8);
        while end > start && (number != 0 || count < mincount) {
            'select: {
                let entry = match format {
                    5 => 0,
                    2 => 1,
                    1 => 2,
                    4 => 3,
                    3 => 4,
                    _ => 5,
                };
                if entry <= 0 {
                    mincount = 5;
                    if output != 0 || number % 10 != 0 {
                        end = end.at(-1);
                        self.external.c.memory.set(end, self.external.c.memory.get(self.external.c.png_format_number_digits.at(number % 10)));
                        output = 1;
                    }
                    number /= 10;
                    break 'select;
                }
                if entry <= 1 {
                    mincount = 2;
                }
                if entry <= 2 {
                    end = end.at(-1);
                    self.external.c.memory.set(end, self.external.c.memory.get(self.external.c.png_format_number_digits.at(number % 10)));
                    number /= 10;
                    break 'select;
                }
                if entry <= 3 {
                    mincount = 2;
                }
                if entry <= 4 {
                    end = end.at(-1);
                    self.external.c.memory.set(end, self.external.c.memory.get(self.external.c.png_format_number_digits.at(number & 15)));
                    number >>= 4;
                    break 'select;
                }
                if entry <= 5 {
                    number = 0;
                    break 'select;
                }
            }
            count += 1;
            if format == 5 && count == 5 && end > start {
                if output != 0 {
                    end = end.at(-1);
                    self.external.c.memory.set(end, b'.' as i8);
                } else if number == 0 {
                    end = end.at(-1);
                    self.external.c.memory.set(end, b'0' as i8);
                }
            }
        }
        end
    }

    pub(crate) fn png_warning(&mut self, png_ptr: Ptr<PngStructDef>, warning_message: Ptr<i8>) {
        let mut offset: i32 = 0;
        if !png_ptr.is_null() {
            {
                if self.external.c.memory.get(warning_message) as i32 == 35 {
                    offset = 1;
                    'repeat: while offset < 15 {
                        if self.external.c.memory.get(warning_message.at(offset)) as i32 == b' ' as i32 {
                            break 'repeat;
                        }
                        offset += 1;
                    }
                }
            }
        }
        if !png_ptr.is_null() && !self.external.c.memory.get(png_ptr.warning_fn()).is_null() {
            self.call_9(self.external.c.memory.get(png_ptr.warning_fn()), png_ptr.cast::<Void>().cast::<PngStructDef>(), warning_message.at(offset));
        } else {
            self.png_default_warning(png_ptr, warning_message.at(offset));
        }
    }

    pub(crate) fn png_benign_error(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) {
        if self.external.c.memory.get(png_ptr.flags()) & 1048576 != 0 {
            if self.external.c.memory.get(png_ptr.mode()) & 32768 != 0 && self.external.c.memory.get(png_ptr.chunk_name()) != 0 {
                self.png_chunk_warning(png_ptr, error_message);
            } else {
                self.png_warning(png_ptr, error_message);
            }
        } else if self.external.c.memory.get(png_ptr.mode()) & 32768 != 0 && self.external.c.memory.get(png_ptr.chunk_name()) != 0 {
            self.png_chunk_error(png_ptr, error_message);
        } else {
            self.png_error(png_ptr, error_message);
        }
    }

    pub(crate) fn png_app_warning(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) {
        if self.external.c.memory.get(png_ptr.flags()) & 2097152 != 0 {
            self.png_warning(png_ptr, error_message);
        } else {
            self.png_error(png_ptr, error_message);
        }
    }

    pub(crate) fn png_app_error(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) {
        if self.external.c.memory.get(png_ptr.flags()) & 4194304 != 0 {
            self.png_warning(png_ptr, error_message);
        } else {
            self.png_error(png_ptr, error_message);
        }
    }

    fn png_format_buffer(&mut self, png_ptr: Ptr<PngStructDef>, buffer: Ptr<i8>, error_message: Ptr<i8>) {
        let chunk_name: u32 = self.external.c.memory.get(png_ptr.chunk_name());
        let mut iout: i32 = 0;
        let mut ishift: i32 = 24;
        while ishift >= 0 {
            let c: i32 = (chunk_name >> ishift) as i32 & 255;
            ishift -= 8;
            if c < 65 || c > 122 || c > 90 && c < 97 {
                let old = iout;
                iout += 1;
                self.external.c.memory.set(buffer.at(old), 91);
                let old_2 = iout;
                iout += 1;
                self.external.c.memory.set(buffer.at(old_2), self.external.c.memory.get(self.external.c.png_digit.at((c & 240) >> 4)));
                let old_3 = iout;
                iout += 1;
                self.external.c.memory.set(buffer.at(old_3), self.external.c.memory.get(self.external.c.png_digit.at(c & 15)));
                let old_4 = iout;
                iout += 1;
                self.external.c.memory.set(buffer.at(old_4), 93);
            } else {
                let old_5 = iout;
                iout += 1;
                self.external.c.memory.set(buffer.at(old_5), c as i8);
            }
        }
        if error_message.is_null() {
            self.external.c.memory.set(buffer.at(iout), b'\0' as i8);
        } else {
            let mut iin: i32 = 0;
            let old_6 = iout;
            iout += 1;
            self.external.c.memory.set(buffer.at(old_6), b':' as i8);
            let old_7 = iout;
            iout += 1;
            self.external.c.memory.set(buffer.at(old_7), b' ' as i8);
            while iin < 195 && self.external.c.memory.get(error_message.at(iin)) as i32 != b'\0' as i32 {
                let old_8 = iin;
                iin += 1;
                let old_9 = iout;
                iout += 1;
                self.external.c.memory.set(buffer.at(old_9), self.external.c.memory.get(error_message.at(old_8)));
            }
            self.external.c.memory.set(buffer.at(iout), b'\0' as i8);
        }
    }

    pub(crate) fn png_chunk_error(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) -> ! {
        let frame = self.external.c.memory.enter();
        let msg = self.external.c.memory.local::<i8>(214);
        if png_ptr.is_null() {
            self.png_error(png_ptr, error_message);
        } else {
            self.png_format_buffer(png_ptr, msg, error_message);
            self.png_error(png_ptr, msg);
        }
    }

    pub(crate) fn png_chunk_warning(&mut self, png_ptr: Ptr<PngStructDef>, warning_message: Ptr<i8>) {
        let frame = self.external.c.memory.enter();
        let msg = self.external.c.memory.local::<i8>(214);
        if png_ptr.is_null() {
            self.png_warning(png_ptr, warning_message);
        } else {
            self.png_format_buffer(png_ptr, msg, warning_message);
            self.png_warning(png_ptr, msg);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_chunk_benign_error(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) {
        if self.external.c.memory.get(png_ptr.flags()) & 1048576 != 0 {
            self.png_chunk_warning(png_ptr, error_message);
        } else {
            self.png_chunk_error(png_ptr, error_message);
        }
    }

    pub(crate) fn png_chunk_report(&mut self, png_ptr: Ptr<PngStructDef>, message: Ptr<i8>, error: i32) {
        if self.external.c.memory.get(png_ptr.mode()) & 32768 != 0 {
            if error < 2 {
                self.png_chunk_warning(png_ptr, message);
            } else {
                self.png_chunk_benign_error(png_ptr, message);
            }
        } else if self.external.c.memory.get(png_ptr.mode()) & 32768 == 0 {
            if error < 1 {
                self.png_app_warning(png_ptr, message);
            } else {
                self.png_app_error(png_ptr, message);
            }
        }
    }

    pub(crate) fn png_fixed_error(&mut self, png_ptr: Ptr<PngStructDef>, name: Ptr<i8>) -> ! {
        let frame = self.external.c.memory.enter();
        let msg = self.external.c.memory.local::<i8>(220);
        let mut iin: u32 = 0;
        self.external.c.memory.memcpy(msg.cast::<Void>(), c!(b"fixed point overflow in ").cast::<Void>(), 24);
        iin = 0;
        if !name.is_null() {
            while iin < 195 && self.external.c.memory.get(name.at(iin)) as i32 != 0 {
                self.external.c.memory.set(msg.at(24_u64.wrapping_add(iin as u64)), self.external.c.memory.get(name.at(iin)));
                iin = iin.wrapping_add(1);
            }
        }
        self.external.c.memory.set(msg.at(24_u64.wrapping_add(iin as u64)), 0);
        self.png_error(png_ptr, msg);
    }

    pub(crate) fn png_set_longjmp_fn(&mut self, png_ptr: Ptr<PngStructDef>, longjmp_fn: Function, jmp_buf_size: u64) -> Ptr<[JmpBufTag; 1]> {
        if png_ptr.is_null() {
            return Ptr::null();
        }
        if self.external.c.memory.get(png_ptr.jmp_buf_ptr()).is_null() {
            self.external.c.memory.set(png_ptr.jmp_buf_size(), 0);
            if jmp_buf_size <= 200 {
                self.external.c.memory.set(png_ptr.jmp_buf_ptr(), png_ptr.jmp_buf_local().cast::<[JmpBufTag; 1]>());
            } else {
                let value = self.png_malloc_warn(png_ptr, jmp_buf_size).cast::<[JmpBufTag; 1]>();
                self.external.c.memory.set(png_ptr.jmp_buf_ptr(), value);
                if self.external.c.memory.get(png_ptr.jmp_buf_ptr()).is_null() {
                    return Ptr::null();
                }
                self.external.c.memory.set(png_ptr.jmp_buf_size(), jmp_buf_size);
            }
        } else {
            let mut size: u64 = self.external.c.memory.get(png_ptr.jmp_buf_size());
            if size == 0 {
                size = 200;
                if self.external.c.memory.get(png_ptr.jmp_buf_ptr()) != png_ptr.jmp_buf_local().cast::<[JmpBufTag; 1]>() {
                    self.png_error(png_ptr, c!(b"Libpng jmp_buf still allocated"));
                }
            }
            if size != jmp_buf_size {
                self.png_warning(png_ptr, c!(b"Application jmp_buf size changed"));
                return Ptr::null();
            }
        }
        self.external.c.memory.set(png_ptr.longjmp_fn(), longjmp_fn);
        self.external.c.memory.get(png_ptr.jmp_buf_ptr())
    }

    pub(crate) fn png_free_jmpbuf(&mut self, png_ptr: Ptr<PngStructDef>) {
        let frame = self.external.c.memory.enter();
        let free_jmp_buf = self.external.c.memory.local::<JmpBufTag>(1);
        if !png_ptr.is_null() {
            let jb: Ptr<[JmpBufTag; 1]> = self.external.c.memory.get(png_ptr.jmp_buf_ptr());
            if !jb.is_null() && self.external.c.memory.get(png_ptr.jmp_buf_size()) > 0 {
                if jb != png_ptr.jmp_buf_local().cast::<[JmpBufTag; 1]>() {
                    if self.external.c.memory._setjmp(free_jmp_buf) == 0 {
                        self.external.c.memory.set(png_ptr.jmp_buf_ptr(), free_jmp_buf.cast::<[JmpBufTag; 1]>());
                        self.external.c.memory.set(png_ptr.jmp_buf_size(), 0);
                        self.external.c.memory.set(png_ptr.longjmp_fn(), LONGJMP);
                        self.png_free(png_ptr, jb.cast::<Void>());
                    }
                }
            }
            self.external.c.memory.set(png_ptr.jmp_buf_size(), 0);
            self.external.c.memory.set(png_ptr.jmp_buf_ptr(), Ptr::null());
            self.external.c.memory.set(png_ptr.longjmp_fn(), Function::NULL);
        }
        self.external.c.memory.leave(frame);
    }

    fn png_default_error(&mut self, png_ptr: Ptr<PngStructDef>, error_message: Ptr<i8>) -> ! {
        {
            self.external.c.memory.fprintf(STDERR, c!(b"libpng error: %s"), &[(if !error_message.is_null() { error_message } else { c!(b"undefined") }).into()]);
            self.external.c.memory.fprintf(STDERR, c!(b"\n"), &[]);
        }
        self.png_longjmp(png_ptr, 1);
    }

    fn png_longjmp(&mut self, png_ptr: Ptr<PngStructDef>, val: i32) -> ! {
        if !png_ptr.is_null() && !self.external.c.memory.get(png_ptr.longjmp_fn()).is_null() && !self.external.c.memory.get(png_ptr.jmp_buf_ptr()).is_null() {
            self.call_10(self.external.c.memory.get(png_ptr.longjmp_fn()), self.external.c.memory.get(png_ptr.jmp_buf_ptr()).elements(), val);
        }
        self.abort();
    }

    fn png_default_warning(&mut self, png_ptr: Ptr<PngStructDef>, warning_message: Ptr<i8>) {
        {
            self.external.c.memory.fprintf(STDERR, c!(b"libpng warning: %s"), &[warning_message.into()]);
            self.external.c.memory.fprintf(STDERR, c!(b"\n"), &[]);
        }
    }

    pub(crate) fn png_set_error_fn(&mut self, png_ptr: Ptr<PngStructDef>, error_ptr: Ptr<Void>, error_fn: Function, warning_fn: Function) {
        if png_ptr.is_null() {
            return;
        }
        self.external.c.memory.set(png_ptr.error_ptr(), error_ptr);
        self.external.c.memory.set(png_ptr.error_fn(), error_fn);
        self.external.c.memory.set(png_ptr.warning_fn(), warning_fn);
    }
}
