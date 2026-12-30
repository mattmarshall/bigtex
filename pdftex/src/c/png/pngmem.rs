//! From `pngmem`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_destroy_png_struct(&mut self, png_ptr: Ptr<PngStructDef>) {
        let frame = self.external.c.memory.enter();
        let dummy_struct = self.external.c.memory.local::<PngStructDef>(1);
        if !png_ptr.is_null() {
            self.external.c.memory.copy(dummy_struct, png_ptr);
            self.external.c.memory.memset(png_ptr.cast::<Void>(), 0, 1264);
            self.png_free(dummy_struct, png_ptr.cast::<Void>());
            self.png_free_jmpbuf(dummy_struct);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_calloc(&mut self, png_ptr: Ptr<PngStructDef>, size: u64) -> Ptr<Void> {
        let mut ret: Ptr<Void> = Ptr::null();
        ret = self.png_malloc(png_ptr, size);
        if !ret.is_null() {
            self.external.c.memory.memset(ret, 0, size);
        }
        ret
    }

    pub(crate) fn png_malloc_base(&mut self, png_ptr: Ptr<PngStructDef>, size: u64) -> Ptr<Void> {
        if size > 0 && size <= 18446744073709551615 {
            if !png_ptr.is_null() && !self.external.c.memory.get(png_ptr.malloc_fn()).is_null() {
                return self.call_11(self.external.c.memory.get(png_ptr.malloc_fn()), png_ptr.cast::<Void>().cast::<PngStructDef>(), size);
            } else {
                return self.external.c.memory.malloc(size);
            }
        } else {
            return Ptr::null();
        }
    }

    fn png_malloc_array_checked(&mut self, png_ptr: Ptr<PngStructDef>, nelements: i32, element_size: u64) -> Ptr<Void> {
        let req: u64 = nelements as u64;
        if req <= 18446744073709551615 / element_size {
            return self.png_malloc_base(png_ptr, req.wrapping_mul(element_size));
        }
        Ptr::null()
    }

    pub(crate) fn png_malloc_array(&mut self, png_ptr: Ptr<PngStructDef>, nelements: i32, element_size: u64) -> Ptr<Void> {
        if nelements <= 0 || element_size == 0 {
            self.png_error(png_ptr, c!(b"internal error: array alloc"));
        }
        self.png_malloc_array_checked(png_ptr, nelements, element_size)
    }

    pub(crate) fn png_realloc_array(&mut self, png_ptr: Ptr<PngStructDef>, old_array: Ptr<Void>, old_elements: i32, add_elements: i32, element_size: u64) -> Ptr<Void> {
        if add_elements <= 0 || element_size == 0 || old_elements < 0 || old_array.is_null() && old_elements > 0 {
            self.png_error(png_ptr, c!(b"internal error: array realloc"));
        }
        if add_elements <= 2147483647 - old_elements {
            let new_array: Ptr<Void> = self.png_malloc_array_checked(png_ptr, old_elements + add_elements, element_size);
            if !new_array.is_null() {
                if old_elements > 0 {
                    self.external.c.memory.memcpy(new_array, old_array, element_size.wrapping_mul(old_elements as u32 as u64));
                }
                self.external.c.memory.memset(new_array.cast::<i8>().at(element_size.wrapping_mul(old_elements as u32 as u64)).cast::<Void>(), 0, element_size.wrapping_mul(add_elements as u32 as u64));
                return new_array;
            }
        }
        Ptr::null()
    }

    pub(crate) fn png_malloc(&mut self, png_ptr: Ptr<PngStructDef>, size: u64) -> Ptr<Void> {
        let mut ret: Ptr<Void> = Ptr::null();
        if png_ptr.is_null() {
            return Ptr::null();
        }
        ret = self.png_malloc_base(png_ptr, size);
        if ret.is_null() {
            self.png_error(png_ptr, c!(b"Out of memory"));
        }
        ret
    }

    pub(crate) fn png_malloc_warn(&mut self, png_ptr: Ptr<PngStructDef>, size: u64) -> Ptr<Void> {
        if !png_ptr.is_null() {
            let ret: Ptr<Void> = self.png_malloc_base(png_ptr, size);
            if !ret.is_null() {
                return ret;
            }
            self.png_warning(png_ptr, c!(b"Out of memory"));
        }
        Ptr::null()
    }

    pub(crate) fn png_free(&mut self, png_ptr: Ptr<PngStructDef>, ptr: Ptr<Void>) {
        if png_ptr.is_null() || ptr.is_null() {
            return;
        }
        if !self.external.c.memory.get(png_ptr.free_fn()).is_null() {
            self.call_12(self.external.c.memory.get(png_ptr.free_fn()), png_ptr.cast::<Void>().cast::<PngStructDef>(), ptr);
        } else {
            self.png_free_default(png_ptr, ptr);
        }
    }

    fn png_free_default(&mut self, png_ptr: Ptr<PngStructDef>, ptr: Ptr<Void>) {
        if png_ptr.is_null() || ptr.is_null() {
            return;
        }
        self.external.c.memory.free(ptr);
    }

    pub(crate) fn png_set_mem_fn(&mut self, png_ptr: Ptr<PngStructDef>, mem_ptr: Ptr<Void>, malloc_fn: Function, free_fn: Function) {
        if !png_ptr.is_null() {
            self.external.c.memory.set(png_ptr.mem_ptr(), mem_ptr);
            self.external.c.memory.set(png_ptr.malloc_fn(), malloc_fn);
            self.external.c.memory.set(png_ptr.free_fn(), free_fn);
        }
    }
}
