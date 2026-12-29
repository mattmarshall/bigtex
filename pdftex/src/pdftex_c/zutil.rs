impl Tex {
    fn zlibVersion(&mut self) -> Ptr<i8> {
        c!(b"1.2.13")
    }

    fn zcalloc(&mut self, opaque: Ptr<Void>, items: u32, size: u32) -> Ptr<Void> {
        self.external.c.memory.malloc(items.wrapping_mul(size) as u64)
    }

    fn zcfree(&mut self, opaque: Ptr<Void>, ptr: Ptr<Void>) {
        self.external.c.memory.free(ptr);
    }
}
