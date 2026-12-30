//! From `writezip`.

use crate::Tex;
use crate::c::pdftex_externals::PDF_FILE;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn writezip(&mut self, finish: i32) {
        let mut err: i32 = 0;
        let level: i32 = self.equivalents.get_pdf_compress_level();
        assert!(level > 0);
        self.external.c.cur_file_name = Ptr::null();
        if self.pdf_objects.pdf_stream_length as i64 == 0 {
            if self.external.c.zipbuf.is_null() {
                self.external.c.zipbuf = self.external.c.memory.xmalloc(32768).cast::<i8>();
                self.external.c.memory.set(self.external.c.c_stream.zalloc(), Function::NULL);
                self.external.c.memory.set(self.external.c.c_stream.zfree(), Function::NULL);
                self.external.c.memory.set(self.external.c.c_stream.opaque(), Ptr::null());
                if self.deflateInit_(self.external.c.c_stream, level, c!(b"1.2.13"), 112) != 0 {
                    let value = self.deflateInit_(self.external.c.c_stream, level, c!(b"1.2.13"), 112);
                    self.pdftex_fail(c!(b"zlib: %s() failed (error code %d)"), &[c!(b"deflateInit").into(), value.into()]);
                }
            } else if level != self.external.c.writezip_level_old {
                if self.deflateEnd(self.external.c.c_stream) != 0 {
                    let value_2 = self.deflateEnd(self.external.c.c_stream);
                    self.pdftex_fail(c!(b"zlib: %s() failed (error code %d)"), &[c!(b"deflateEnd").into(), value_2.into()]);
                }
                self.external.c.memory.set(self.external.c.c_stream.zalloc(), Function::NULL);
                self.external.c.memory.set(self.external.c.c_stream.zfree(), Function::NULL);
                self.external.c.memory.set(self.external.c.c_stream.opaque(), Ptr::null());
                if self.deflateInit_(self.external.c.c_stream, level, c!(b"1.2.13"), 112) != 0 {
                    let value_3 = self.deflateInit_(self.external.c.c_stream, level, c!(b"1.2.13"), 112);
                    self.pdftex_fail(c!(b"zlib: %s() failed (error code %d)"), &[c!(b"deflateInit").into(), value_3.into()]);
                }
            } else if self.deflateReset(self.external.c.c_stream) != 0 {
                let value_4 = self.deflateReset(self.external.c.c_stream);
                self.pdftex_fail(c!(b"zlib: %s() failed (error code %d)"), &[c!(b"deflateReset").into(), value_4.into()]);
            }
            self.external.c.writezip_level_old = level;
            self.external.c.memory.set(self.external.c.c_stream.next_out(), self.external.c.zipbuf.cast::<u8>());
            self.external.c.memory.set(self.external.c.c_stream.avail_out(), 32768);
        }
        assert!(!self.external.c.zipbuf.is_null());
        let copy = self.pdf_buffer_copy();
        self.external.c.memory.set(self.external.c.c_stream.next_in(), copy);
        self.external.c.memory.set(self.external.c.c_stream.avail_in(), self.pdf_output.pdf_ptr as u32);
        loop {
            if self.external.c.memory.get(self.external.c.c_stream.avail_out()) == 0 {
                let value_5 = self.xfwrite(self.external.c.zipbuf.cast::<Void>(), 1, 32768, PDF_FILE);
                self.pdf_output.pdf_gone = (self.pdf_output.pdf_gone as i64 as u64).wrapping_add(value_5) as i64 as i32;
                self.pdf_objects.pdf_last_byte = self.external.c.memory.get(self.external.c.zipbuf.at(32767)) as u8 as i32;
                self.external.c.memory.set(self.external.c.c_stream.next_out(), self.external.c.zipbuf.cast::<u8>());
                self.external.c.memory.set(self.external.c.c_stream.avail_out(), 32768);
            }
            err = self.deflate(self.external.c.c_stream, if finish != 0 { 4 } else { 0 });
            if finish != 0 && err == 1 {
                break;
            }
            if err != 0 {
                self.pdftex_fail(c!(b"zlib: %s() failed (error code %d)"), &[c!(b"deflate").into(), err.into()]);
            }
            if finish == 0 && self.external.c.memory.get(self.external.c.c_stream.avail_in()) == 0 {
                break;
            }
        }
        if finish != 0 {
            if self.external.c.memory.get(self.external.c.c_stream.avail_out()) < 32768 {
                let value_6 = self.xfwrite(self.external.c.zipbuf.cast::<Void>(), 1, 32768_u32.wrapping_sub(self.external.c.memory.get(self.external.c.c_stream.avail_out())) as u64, PDF_FILE);
                self.pdf_output.pdf_gone = (self.pdf_output.pdf_gone as i64 as u64).wrapping_add(value_6) as i64 as i32;
                self.pdf_objects.pdf_last_byte = self.external.c.memory.get(self.external.c.zipbuf.at(32768_u32.wrapping_sub(self.external.c.memory.get(self.external.c.c_stream.avail_out())).wrapping_sub(1))) as u8 as i32;
            }
            self.xfflush(PDF_FILE);
        }
        self.pdf_objects.pdf_stream_length = self.external.c.memory.get(self.external.c.c_stream.total_out()) as i64 as i32;
    }

    pub(crate) fn zip_free(&mut self) {
        if !self.external.c.zipbuf.is_null() {
            if self.deflateEnd(self.external.c.c_stream) != 0 {
                let value = self.deflateEnd(self.external.c.c_stream);
                self.pdftex_fail(c!(b"zlib: %s() failed (error code %d)"), &[c!(b"deflateEnd").into(), value.into()]);
            }
            self.external.c.memory.free(self.external.c.zipbuf.cast::<Void>());
        }
    }
}
