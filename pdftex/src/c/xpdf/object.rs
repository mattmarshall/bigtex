//! From `Object`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn Object_getTypeName(&mut self, this: Ptr<Object>) -> Ptr<i8> {
        self.external.c.memory.get(self.external.c.objTypeNames.at(self.external.c.memory.get(this.type_())))
    }

    pub(crate) fn Object_free(&mut self, this: Ptr<Object>) {
        match self.external.c.memory.get(this.type_()) as i32 {
            3 => {
                self.GString_delete(self.external.c.memory.get(this.either().string()));
            }
            4 => {
                self.gfree(self.external.c.memory.get(this.either().name()).cast::<Void>());
            }
            6 => {
                if self.Array_decRef(self.external.c.memory.get(this.either().array())) == 0 {
                    self.Array_delete(self.external.c.memory.get(this.either().array()));
                }
            }
            7 => {
                if self.Dict_decRef(self.external.c.memory.get(this.either().dict())) == 0 {
                    self.Dict_delete(self.external.c.memory.get(this.either().dict()));
                }
            }
            8 => {
                self.Stream_delete(self.external.c.memory.get(this.either().stream()));
            }
            10 => {
                self.gfree(self.external.c.memory.get(this.either().cmd()).cast::<Void>());
            }
            _ => {

            }
        }
        self.external.c.memory.set(this.type_(), 13);
    }

    pub(crate) fn Object_copy(&mut self, this: Ptr<Object>, obj: Ptr<Object>) -> Ptr<Object> {
        self.external.c.memory.copy(obj, this);
        match self.external.c.memory.get(this.type_()) as i32 {
            3 => {
                let value = self.GString_copy(self.external.c.memory.get(this.either().string()));
                self.external.c.memory.set(obj.either().string(), value);
            }
            4 => {
                let value_2 = self.copyString(self.external.c.memory.get(this.either().name()));
                self.external.c.memory.set(obj.either().name(), value_2);
            }
            6 => {
                self.Array_incRef(self.external.c.memory.get(this.either().array()));
            }
            7 => {
                self.Dict_incRef(self.external.c.memory.get(this.either().dict()));
            }
            8 => {
                let value_3 = self.Stream_copy_virtual(self.external.c.memory.get(this.either().stream()));
                self.external.c.memory.set(obj.either().stream(), value_3);
            }
            10 => {
                let value_4 = self.copyString(self.external.c.memory.get(this.either().cmd()));
                self.external.c.memory.set(obj.either().cmd(), value_4);
            }
            _ => {

            }
        }
        obj
    }

    pub(crate) fn Object_fetch(&mut self, this: Ptr<Object>, xref: Ptr<XRef>, obj: Ptr<Object>, recursion: i32) -> Ptr<Object> {
        if self.external.c.memory.get(this.type_()) as i32 == 9 && !xref.is_null() { self.XRef_fetch(xref, self.external.c.memory.get(this.either().ref_().num()), self.external.c.memory.get(this.either().ref_().gen_()), obj, recursion) } else { self.Object_copy(this, obj) }
    }

    pub(crate) fn Object_initDict(&mut self, this: Ptr<Object>, xref: Ptr<XRef>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 7);
        let value = self.Dict_new(xref);
        self.external.c.memory.set(this.either().dict(), value);
        this
    }

    pub(crate) fn Object_initArray(&mut self, this: Ptr<Object>, xref: Ptr<XRef>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 6);
        let value = self.Array_new(xref);
        self.external.c.memory.set(this.either().array(), value);
        this
    }

    pub(crate) fn Object_initStream(&mut self, this: Ptr<Object>, streamA: Ptr<Stream>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 8);
        self.external.c.memory.set(this.either().stream(), streamA);
        this
    }

    pub(crate) fn Object_initDict_2(&mut self, this: Ptr<Object>, dictA: Ptr<Dict>) -> Ptr<Object> {
        self.external.c.memory.set(this.type_(), 7);
        self.external.c.memory.set(this.either().dict(), dictA);
        self.Dict_incRef(self.external.c.memory.get(this.either().dict()));
        this
    }
}
