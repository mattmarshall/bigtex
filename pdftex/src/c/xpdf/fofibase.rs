//! From `FoFiBase`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn FoFiBase_getU8(&mut self, this: Ptr<FoFiBase>, pos: i32, ok: Ptr<i32>) -> i32 {
        if pos < 0 || pos >= self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(ok, 0);
            return 0;
        }
        self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos)) as i32
    }

    pub(crate) fn FoFiBase_drop(&mut self, this: Ptr<FoFiBase>) {
        self.external.c.memory.set(this.class(), 39);
        if self.external.c.memory.get(this.freeFileData()) != 0 {
            self.gfree(self.external.c.memory.get(this.fileData()).cast::<Void>());
        }
    }

    pub(crate) fn FoFiBase_getU16BE(&mut self, this: Ptr<FoFiBase>, pos: i32, ok: Ptr<i32>) -> i32 {
        let mut x: i32 = 0;
        if pos < 0 || pos > 2147483646 || pos + 1 >= self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(ok, 0);
            return 0;
        }
        x = self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos)) as i32;
        x = (x << 8) + self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 1)) as i32;
        x
    }

    pub(crate) fn FoFiBase_init(&mut self, this: Ptr<FoFiBase>, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32) {
        self.external.c.memory.set(this.class(), 39);
        let value = fileA.cast::<u8>();
        self.external.c.memory.set(this.file(), value);
        self.external.c.memory.set(this.fileData(), value);
        self.external.c.memory.set(this.len(), lenA);
        self.external.c.memory.set(this.freeFileData(), freeFileDataA);
    }

    pub(crate) fn FoFiBase_getUVarBE(&mut self, this: Ptr<FoFiBase>, pos: i32, size: i32, ok: Ptr<i32>) -> u32 {
        let mut x: u32 = 0;
        let mut i: i32 = 0;
        if pos < 0 || pos > 2147483647 - size || pos + size > self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(ok, 0);
            return 0;
        }
        x = 0;
        i = 0;
        while i < size {
            x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + i)) as u32);
            i += 1;
        }
        x
    }

    pub(crate) fn FoFiBase_checkRegion(&mut self, this: Ptr<FoFiBase>, pos: i32, size: i32) -> i32 {
        i32::from(pos >= 0 && size >= 0 && size <= 2147483647 - pos && pos + size <= self.external.c.memory.get(this.len()))
    }

    pub(crate) fn FoFiBase_getU32LE(&mut self, this: Ptr<FoFiBase>, pos: i32, ok: Ptr<i32>) -> u32 {
        let mut x: u32 = 0;
        if pos < 0 || pos > 2147483644 || pos + 3 >= self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(ok, 0);
            return 0;
        }
        x = self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 3)) as u32;
        x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 2)) as u32);
        x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 1)) as u32);
        x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos)) as u32);
        x
    }

    pub(crate) fn FoFiBase_getU32BE(&mut self, this: Ptr<FoFiBase>, pos: i32, ok: Ptr<i32>) -> u32 {
        let mut x: u32 = 0;
        if pos < 0 || pos > 2147483644 || pos + 3 >= self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(ok, 0);
            return 0;
        }
        x = self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos)) as u32;
        x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 1)) as u32);
        x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 2)) as u32);
        x = (x << 8).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 3)) as u32);
        x
    }

    pub(crate) fn FoFiBase_getS16BE(&mut self, this: Ptr<FoFiBase>, pos: i32, ok: Ptr<i32>) -> i32 {
        let mut x: i32 = 0;
        if pos < 0 || pos > 2147483646 || pos + 1 >= self.external.c.memory.get(this.len()) {
            self.external.c.memory.set(ok, 0);
            return 0;
        }
        x = self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos)) as i32;
        x = (x << 8) + self.external.c.memory.get(self.external.c.memory.get(this.file()).at(pos + 1)) as i32;
        if x & 32768 != 0 {
            x |= -65536;
        }
        x
    }

    pub(crate) fn FoFiBase_drop_virtual(&mut self, this: Ptr<FoFiBase>) {
        match self.external.c.memory.get(this.class()) {
            44 => {
                self.FoFiType1_drop(this.cast::<FoFiType1>());
            }
            34 => {
                self.FoFiType1C_drop(this.cast::<FoFiType1C>());
            }
            33 => {
                self.FoFiTrueType_drop(this.cast::<FoFiTrueType>());
            }
            39 => {
                self.FoFiBase_drop(this);
            }
            _ => {}
        }
    }
}
