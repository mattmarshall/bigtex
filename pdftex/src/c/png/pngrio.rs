//! From `pngrio`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_read_data(&mut self, png_ptr: Ptr<PngStructDef>, data: Ptr<u8>, length: u64) {
        if !self.external.c.memory.get(png_ptr.read_data_fn()).is_null() {
            self.call_14(self.external.c.memory.get(png_ptr.read_data_fn()), png_ptr, data, length);
        } else {
            self.png_error(png_ptr, c!(b"Call to NULL read function"));
        }
    }

    pub(crate) fn png_default_read_data(&mut self, png_ptr: Ptr<PngStructDef>, data: Ptr<u8>, length: u64) {
        let mut check: u64 = 0;
        if png_ptr.is_null() {
            return;
        }
        check = self.external.c.memory.fread(data.cast::<Void>(), 1, length, self.external.c.memory.get(png_ptr.io_ptr()).cast::<IoFile>());
        if check != length {
            self.png_error(png_ptr, c!(b"Read Error"));
        }
    }

    pub(crate) fn png_set_read_fn(&mut self, png_ptr: Ptr<PngStructDef>, io_ptr: Ptr<Void>, read_data_fn: Function) {
        if png_ptr.is_null() {
            return;
        }
        self.external.c.memory.set(png_ptr.io_ptr(), io_ptr);
        if !read_data_fn.is_null() {
            self.external.c.memory.set(png_ptr.read_data_fn(), read_data_fn);
        } else {
            self.external.c.memory.set(png_ptr.read_data_fn(), PNG_DEFAULT_READ_DATA);
        }
        if !self.external.c.memory.get(png_ptr.write_data_fn()).is_null() {
            self.external.c.memory.set(png_ptr.write_data_fn(), Function::NULL);
            self.png_warning(png_ptr, c!(b"Can't set both read_data_fn and write_data_fn in the same structure"));
        }
        self.external.c.memory.set(png_ptr.output_flush_fn(), Function::NULL);
    }
}
