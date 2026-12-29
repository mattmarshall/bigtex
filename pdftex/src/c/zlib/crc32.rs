//! From `crc32`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn byte_swap(&mut self, word: u64) -> u64 {
        (word & 18374686479671623680) >> 56 | (word & 71776119061217280) >> 40 | (word & 280375465082880) >> 24 | (word & 1095216660480) >> 8 | (word & 4278190080) << 8 | (word & 16711680) << 24 | (word & 65280) << 40 | (word & 255) << 56
    }

    fn crc_word(&mut self, mut data: u64) -> u32 {
        let mut k: i32 = 0;
        k = 0;
        while k < 8 {
            data = data >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at(data & 255)) as u64;
            k += 1;
        }
        data as u32
    }

    fn crc_word_big(&mut self, mut data: u64) -> u64 {
        let mut k: i32 = 0;
        k = 0;
        while k < 8 {
            data = data << 8 ^ self.external.c.memory.get(self.external.c.crc_big_table.at(data >> 56 & 255));
            k += 1;
        }
        data
    }

    fn crc32_z(&mut self, mut crc: u64, mut buf: Ptr<u8>, mut len: u64) -> u64 {
        let frame = self.external.c.memory.enter();
        let endian = self.external.c.memory.local::<u32>(1);
        if buf.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        crc = !crc & 4294967295;
        if len >= 47 {
            let mut blks: u64 = 0;
            let mut words: Ptr<u64> = Ptr::null();
            let mut k: i32 = 0;
            while len != 0 && buf.address() & 7 != 0 {
                len = len.wrapping_sub(1);
                let old = buf;
                buf = old.at(1);
                crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old) as u64) & 255)) as u64;
            }
            blks = len / 40;
            len = len.wrapping_sub(blks.wrapping_mul(5).wrapping_mul(8));
            words = buf.cast::<u64>();
            self.external.c.memory.set(endian, 1);
            if self.external.c.memory.get(endian.cast::<u8>()) != 0 {
                let mut crc0: u32 = 0;
                let mut word0: u64 = 0;
                let mut crc1: u32 = 0;
                let mut word1: u64 = 0;
                let mut crc2: u32 = 0;
                let mut word2: u64 = 0;
                let mut crc3: u32 = 0;
                let mut word3: u64 = 0;
                let mut crc4: u32 = 0;
                let mut word4: u64 = 0;
                crc0 = crc as u32;
                crc1 = 0;
                crc2 = 0;
                crc3 = 0;
                crc4 = 0;
                while {
                    blks = blks.wrapping_sub(1);
                    blks != 0
                } {
                    word0 = crc0 as u64 ^ self.external.c.memory.get(words);
                    word1 = crc1 as u64 ^ self.external.c.memory.get(words.at(1));
                    word2 = crc2 as u64 ^ self.external.c.memory.get(words.at(2));
                    word3 = crc3 as u64 ^ self.external.c.memory.get(words.at(3));
                    word4 = crc4 as u64 ^ self.external.c.memory.get(words.at(4));
                    words = words.at(5);
                    crc0 = self.external.c.memory.get(self.external.c.crc_braid_table.elements().at(word0 & 255));
                    crc1 = self.external.c.memory.get(self.external.c.crc_braid_table.elements().at(word1 & 255));
                    crc2 = self.external.c.memory.get(self.external.c.crc_braid_table.elements().at(word2 & 255));
                    crc3 = self.external.c.memory.get(self.external.c.crc_braid_table.elements().at(word3 & 255));
                    crc4 = self.external.c.memory.get(self.external.c.crc_braid_table.elements().at(word4 & 255));
                    k = 1;
                    while k < 8 {
                        crc0 ^= self.external.c.memory.get(self.external.c.crc_braid_table.at(k).elements().at(word0 >> (k << 3) & 255));
                        crc1 ^= self.external.c.memory.get(self.external.c.crc_braid_table.at(k).elements().at(word1 >> (k << 3) & 255));
                        crc2 ^= self.external.c.memory.get(self.external.c.crc_braid_table.at(k).elements().at(word2 >> (k << 3) & 255));
                        crc3 ^= self.external.c.memory.get(self.external.c.crc_braid_table.at(k).elements().at(word3 >> (k << 3) & 255));
                        crc4 ^= self.external.c.memory.get(self.external.c.crc_braid_table.at(k).elements().at(word4 >> (k << 3) & 255));
                        k += 1;
                    }
                }
                crc = self.crc_word(crc0 as u64 ^ self.external.c.memory.get(words)) as u64;
                crc = self.crc_word(crc1 as u64 ^ self.external.c.memory.get(words.at(1)) ^ crc) as u64;
                crc = self.crc_word(crc2 as u64 ^ self.external.c.memory.get(words.at(2)) ^ crc) as u64;
                crc = self.crc_word(crc3 as u64 ^ self.external.c.memory.get(words.at(3)) ^ crc) as u64;
                crc = self.crc_word(crc4 as u64 ^ self.external.c.memory.get(words.at(4)) ^ crc) as u64;
                words = words.at(5);
            } else {
                let mut crc0: u64 = 0;
                let mut word0: u64 = 0;
                let mut comb: u64 = 0;
                let mut crc1: u64 = 0;
                let mut word1: u64 = 0;
                let mut crc2: u64 = 0;
                let mut word2: u64 = 0;
                let mut crc3: u64 = 0;
                let mut word3: u64 = 0;
                let mut crc4: u64 = 0;
                let mut word4: u64 = 0;
                crc0 = self.byte_swap(crc);
                crc1 = 0;
                crc2 = 0;
                crc3 = 0;
                crc4 = 0;
                while {
                    blks = blks.wrapping_sub(1);
                    blks != 0
                } {
                    word0 = crc0 ^ self.external.c.memory.get(words);
                    word1 = crc1 ^ self.external.c.memory.get(words.at(1));
                    word2 = crc2 ^ self.external.c.memory.get(words.at(2));
                    word3 = crc3 ^ self.external.c.memory.get(words.at(3));
                    word4 = crc4 ^ self.external.c.memory.get(words.at(4));
                    words = words.at(5);
                    crc0 = self.external.c.memory.get(self.external.c.crc_braid_big_table.elements().at(word0 & 255));
                    crc1 = self.external.c.memory.get(self.external.c.crc_braid_big_table.elements().at(word1 & 255));
                    crc2 = self.external.c.memory.get(self.external.c.crc_braid_big_table.elements().at(word2 & 255));
                    crc3 = self.external.c.memory.get(self.external.c.crc_braid_big_table.elements().at(word3 & 255));
                    crc4 = self.external.c.memory.get(self.external.c.crc_braid_big_table.elements().at(word4 & 255));
                    k = 1;
                    while k < 8 {
                        crc0 ^= self.external.c.memory.get(self.external.c.crc_braid_big_table.at(k).elements().at(word0 >> (k << 3) & 255));
                        crc1 ^= self.external.c.memory.get(self.external.c.crc_braid_big_table.at(k).elements().at(word1 >> (k << 3) & 255));
                        crc2 ^= self.external.c.memory.get(self.external.c.crc_braid_big_table.at(k).elements().at(word2 >> (k << 3) & 255));
                        crc3 ^= self.external.c.memory.get(self.external.c.crc_braid_big_table.at(k).elements().at(word3 >> (k << 3) & 255));
                        crc4 ^= self.external.c.memory.get(self.external.c.crc_braid_big_table.at(k).elements().at(word4 >> (k << 3) & 255));
                        k += 1;
                    }
                }
                comb = self.crc_word_big(crc0 ^ self.external.c.memory.get(words));
                comb = self.crc_word_big(crc1 ^ self.external.c.memory.get(words.at(1)) ^ comb);
                comb = self.crc_word_big(crc2 ^ self.external.c.memory.get(words.at(2)) ^ comb);
                comb = self.crc_word_big(crc3 ^ self.external.c.memory.get(words.at(3)) ^ comb);
                comb = self.crc_word_big(crc4 ^ self.external.c.memory.get(words.at(4)) ^ comb);
                words = words.at(5);
                crc = self.byte_swap(comb);
            }
            buf = words.cast::<u8>();
        }
        while len >= 8 {
            len = len.wrapping_sub(8);
            let old_2 = buf;
            buf = old_2.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_2) as u64) & 255)) as u64;
            let old_3 = buf;
            buf = old_3.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_3) as u64) & 255)) as u64;
            let old_4 = buf;
            buf = old_4.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_4) as u64) & 255)) as u64;
            let old_5 = buf;
            buf = old_5.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_5) as u64) & 255)) as u64;
            let old_6 = buf;
            buf = old_6.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_6) as u64) & 255)) as u64;
            let old_7 = buf;
            buf = old_7.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_7) as u64) & 255)) as u64;
            let old_8 = buf;
            buf = old_8.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_8) as u64) & 255)) as u64;
            let old_9 = buf;
            buf = old_9.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_9) as u64) & 255)) as u64;
        }
        while len != 0 {
            len = len.wrapping_sub(1);
            let old_10 = buf;
            buf = old_10.at(1);
            crc = crc >> 8 ^ self.external.c.memory.get(self.external.c.crc_table.at((crc ^ self.external.c.memory.get(old_10) as u64) & 255)) as u64;
        }
        let result = crc ^ 4294967295;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn crc32(&mut self, crc: u64, buf: Ptr<u8>, len: u32) -> u64 {
        self.crc32_z(crc, buf, len as u64)
    }
}
