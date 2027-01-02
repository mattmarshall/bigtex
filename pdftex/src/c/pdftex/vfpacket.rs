//! From `vfpacket`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn newvfpacket(&mut self, f: i32) -> i32 {
        let mut i: i32 = 0;
        let n: i32 = self.fonts.font_ec[f as usize] as i32 - self.fonts.font_bc[f as usize] as i32 + 1;
        if self.external.c.vf_array.is_null() {
            self.external.c.vf_limit = 256;
            if 1 > self.external.c.vf_limit as u32 {
                self.external.c.vf_limit = 1;
            }
            self.external.c.vf_array = self.external.c.memory.xmalloc(self.external.c.vf_limit.wrapping_mul(24)).cast::<VfEntry>();
            self.external.c.vf_ptr = self.external.c.vf_array;
        } else if (self.external.c.vf_ptr.since(self.external.c.vf_array) + 1) as u32 > self.external.c.vf_limit as u32 {
            self.external.c.last_ptr_index = self.external.c.vf_ptr.since(self.external.c.vf_array) as u64;
            self.external.c.vf_limit = self.external.c.vf_limit.wrapping_mul(2);
            if (self.external.c.vf_ptr.since(self.external.c.vf_array) + 1) as u32 > self.external.c.vf_limit as u32 {
                self.external.c.vf_limit = (self.external.c.vf_ptr.since(self.external.c.vf_array) + 1) as u64;
            }
            if self.external.c.vf_limit as u32 > 2147483647 {
                self.pdftex_fail(c!(b"vf_array exceeds size limit"), &[]);
            }
            self.external.c.vf_array = self.external.c.memory.xrealloc(self.external.c.vf_array.cast::<Void>(), self.external.c.vf_limit.wrapping_mul(24)).cast::<VfEntry>();
            self.external.c.vf_ptr = self.external.c.vf_array.at(self.external.c.last_ptr_index);
        }
        let value = self.external.c.memory.xmalloc((n as u64).wrapping_mul(4)).cast::<i32>();
        self.external.c.memory.set(self.external.c.vf_ptr.len(), value);
        let value_2 = self.external.c.memory.xmalloc((n as u64).wrapping_mul(8)).cast::<Ptr<i8>>();
        self.external.c.memory.set(self.external.c.vf_ptr.data(), value_2);
        self.external.c.memory.set(self.external.c.vf_ptr.char_count(), n);
        i = 0;
        while i < n {
            self.external.c.memory.set(self.external.c.memory.get(self.external.c.vf_ptr.data()).at(i), Ptr::null());
            self.external.c.memory.set(self.external.c.memory.get(self.external.c.vf_ptr.len()).at(i), 0);
            i += 1;
        }
        let old = self.external.c.vf_ptr;
        self.external.c.vf_ptr = old.at(1);
        old.since(self.external.c.vf_array) as i32
    }

    pub(crate) fn c_storepacket(&mut self, f: i32, c: i32, s: i32) {
        let l: i32 = i32::from(self.strings.str_start[(s + 1) as usize]) - i32::from(self.strings.str_start[s as usize]);
        self.external.c.memory.set(self.external.c.memory.get(self.external.c.vf_array.at(self.pdf_fonts.vf_packet_base[f as usize]).len()).at(c - self.fonts.font_bc[f as usize] as i32), l);
        let value = self.external.c.memory.xmalloc((l as u64).wrapping_mul(1)).cast::<i8>();
        self.external.c.memory.set(self.external.c.memory.get(self.external.c.vf_array.at(self.pdf_fonts.vf_packet_base[f as usize]).data()).at(c - self.fonts.font_bc[f as usize] as i32), value);
        let array = std::mem::take(&mut self.strings.str_pool);
        let lent: Ptr<u8> = self.external.c.memory.borrow(array);
        self.external.c.memory.bcopy(lent.at(i32::from(self.strings.str_start[s as usize])).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.vf_array.at(self.pdf_fonts.vf_packet_base[f as usize]).data()).at(c - self.fonts.font_bc[f as usize] as i32)).cast::<Void>(), l as u32 as u64);
        self.strings.str_pool = self.external.c.memory.give_back(lent);
    }

    pub(crate) fn startpacket(&mut self, f: i32, c: u8) {
        self.external.c.packet_data_ptr = self.external.c.memory.get(self.external.c.memory.get(self.external.c.vf_array.at(self.pdf_fonts.vf_packet_base[f as usize]).data()).at(c as i32 - self.fonts.font_bc[f as usize] as i32));
        self.pdf_fonts.vf_packet_length = self.external.c.memory.get(self.external.c.memory.get(self.external.c.vf_array.at(self.pdf_fonts.vf_packet_base[f as usize]).len()).at(c as i32 - self.fonts.font_bc[f as usize] as i32));
    }

    pub(crate) fn packetbyte(&mut self) -> u8 {
        self.pdf_fonts.vf_packet_length = self.pdf_fonts.vf_packet_length - 1;
        let old = self.external.c.packet_data_ptr;
        self.external.c.packet_data_ptr = old.at(1);
        self.external.c.memory.get(old) as u8
    }

    pub(crate) fn pushpacketstate(&mut self) {
        if self.external.c.packet_array.is_null() {
            self.external.c.packet_limit = 256;
            if 1 > self.external.c.packet_limit as u32 {
                self.external.c.packet_limit = 1;
            }
            self.external.c.packet_array = self.external.c.memory.xmalloc(self.external.c.packet_limit.wrapping_mul(16)).cast::<PacketEntry>();
            self.external.c.packet_ptr = self.external.c.packet_array;
        } else if (self.external.c.packet_ptr.since(self.external.c.packet_array) + 1) as u32 > self.external.c.packet_limit as u32 {
            self.external.c.last_ptr_index = self.external.c.packet_ptr.since(self.external.c.packet_array) as u64;
            self.external.c.packet_limit = self.external.c.packet_limit.wrapping_mul(2);
            if (self.external.c.packet_ptr.since(self.external.c.packet_array) + 1) as u32 > self.external.c.packet_limit as u32 {
                self.external.c.packet_limit = (self.external.c.packet_ptr.since(self.external.c.packet_array) + 1) as u64;
            }
            if self.external.c.packet_limit as u32 > 2147483647 {
                self.pdftex_fail(c!(b"packet_array exceeds size limit"), &[]);
            }
            self.external.c.packet_array = self.external.c.memory.xrealloc(self.external.c.packet_array.cast::<Void>(), self.external.c.packet_limit.wrapping_mul(16)).cast::<PacketEntry>();
            self.external.c.packet_ptr = self.external.c.packet_array.at(self.external.c.last_ptr_index);
        }
        self.external.c.memory.set(self.external.c.packet_ptr.dataptr(), self.external.c.packet_data_ptr);
        self.external.c.memory.set(self.external.c.packet_ptr.len(), self.pdf_fonts.vf_packet_length);
        self.external.c.packet_ptr = self.external.c.packet_ptr.at(1);
    }

    pub(crate) fn poppacketstate(&mut self) {
        if self.external.c.packet_ptr == self.external.c.packet_array {
            self.pdftex_fail(c!(b"packet stack empty, impossible to pop"), &[]);
        }
        self.external.c.packet_ptr = self.external.c.packet_ptr.at(-1);
        self.external.c.packet_data_ptr = self.external.c.memory.get(self.external.c.packet_ptr.dataptr());
        self.pdf_fonts.vf_packet_length = self.external.c.memory.get(self.external.c.packet_ptr.len());
    }

    pub(crate) fn vf_free(&mut self) {
        let mut v: Ptr<VfEntry> = Ptr::null();
        let mut p: Ptr<Ptr<i8>> = Ptr::null();
        if !self.external.c.vf_array.is_null() {
            v = self.external.c.vf_array;
            while v < self.external.c.vf_ptr {
                if !self.external.c.memory.get(v.len()).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(v.len()).cast::<Void>());
                }
                self.external.c.memory.set(v.len(), Ptr::null());
                p = self.external.c.memory.get(v.data());
                while p.since(self.external.c.memory.get(v.data())) < self.external.c.memory.get(v.char_count()) as i64 {
                    if !self.external.c.memory.get(p).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(p).cast::<Void>());
                    }
                    self.external.c.memory.set(p, Ptr::null());
                    p = p.at(1);
                }
                if !self.external.c.memory.get(v.data()).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(v.data()).cast::<Void>());
                }
                self.external.c.memory.set(v.data(), Ptr::null());
                v = v.at(1);
            }
            if !self.external.c.vf_array.is_null() {
                self.external.c.memory.free(self.external.c.vf_array.cast::<Void>());
            }
            self.external.c.vf_array = Ptr::null();
        }
        if !self.external.c.packet_array.is_null() {
            self.external.c.memory.free(self.external.c.packet_array.cast::<Void>());
        }
        self.external.c.packet_array = Ptr::null();
    }
}
