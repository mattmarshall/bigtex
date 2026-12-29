impl Tex {
    fn BuiltinFontWidths_delete(&mut self, object: Ptr<BuiltinFontWidths>) {
        if !object.is_null() {
            self.BuiltinFontWidths_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }
}
