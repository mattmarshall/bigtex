//! From `Decrypt`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::round;

impl Tex {
    pub(crate) fn DecryptStream_getUndecodedStream(&mut self, this: Ptr<DecryptStream>) -> Ptr<Stream> {
        this.cast::<Stream>()
    }

    pub(crate) fn DecryptStream_reset(&mut self, this: Ptr<DecryptStream>) {
        self.Stream_reset_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        match self.external.c.memory.get(this.algo()) as i32 {
            0 => {
                self.external.c.memory.set(this.state().rc4().y(), 0);
                self.external.c.memory.set(this.state().rc4().x(), 0);
                self.rc4InitKey(this.objKey(), self.external.c.memory.get(this.objKeyLength()), this.state().rc4().state());
                self.external.c.memory.set(this.state().rc4().buf(), -1);
            }
            1 => {
                self.aesKeyExpansion(this.state().aes(), this.objKey(), self.external.c.memory.get(this.objKeyLength()), 1);
                self.Stream_getBlock_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), this.state().aes().cbc().cast::<i8>(), 16);
                self.external.c.memory.set(this.state().aes().bufIdx(), 16);
            }
            2 => {
                self.aes256KeyExpansion(this.state().aes256(), this.objKey(), self.external.c.memory.get(this.objKeyLength()));
                self.Stream_getBlock_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), this.state().aes256().cbc().cast::<i8>(), 16);
                self.external.c.memory.set(this.state().aes256().bufIdx(), 16);
            }
            _ => {}
        }
    }

    pub(crate) fn DecryptStream_getChar(&mut self, this: Ptr<DecryptStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let in_ = self.external.c.memory.local::<u8>(16);
        let mut c: i32 = 0;
        c = -1;
        match self.external.c.memory.get(this.algo()) as i32 {
            0 => {
                if self.external.c.memory.get(this.state().rc4().buf()) == -1 {
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                    if c != -1 {
                        let value = self.rc4DecryptByte(this.state().rc4().state(), this.state().rc4().x(), this.state().rc4().y(), c as u8) as i32;
                        self.external.c.memory.set(this.state().rc4().buf(), value);
                    }
                }
                c = self.external.c.memory.get(this.state().rc4().buf());
                self.external.c.memory.set(this.state().rc4().buf(), -1);
            }
            1 => {
                if self.external.c.memory.get(this.state().aes().bufIdx()) == 16 {
                    if self.Stream_getBlock_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), in_.cast::<i8>(), 16) != 16 {
                        self.external.c.memory.leave(frame);
                        return -1;
                    }
                    let value_2 = i32::from(self.Stream_lookChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) == -1);
                    self.aesDecryptBlock(this.state().aes(), in_, value_2);
                }
                if self.external.c.memory.get(this.state().aes().bufIdx()) == 16 {
                    c = -1;
                } else {
                    let old = self.external.c.memory.get(this.state().aes().bufIdx());
                    self.external.c.memory.set(this.state().aes().bufIdx(), old + 1);
                    c = self.external.c.memory.get(this.state().aes().buf().at(old)) as i32;
                }
            }
            2 => {
                if self.external.c.memory.get(this.state().aes256().bufIdx()) == 16 {
                    if self.Stream_getBlock_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), in_.cast::<i8>(), 16) != 16 {
                        self.external.c.memory.leave(frame);
                        return -1;
                    }
                    let value_3 = i32::from(self.Stream_lookChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) == -1);
                    self.aes256DecryptBlock(this.state().aes256(), in_, value_3);
                }
                if self.external.c.memory.get(this.state().aes256().bufIdx()) == 16 {
                    c = -1;
                } else {
                    let old_2 = self.external.c.memory.get(this.state().aes256().bufIdx());
                    self.external.c.memory.set(this.state().aes256().bufIdx(), old_2 + 1);
                    c = self.external.c.memory.get(this.state().aes256().buf().at(old_2)) as i32;
                }
            }
            _ => {}
        }
        let result = c;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn DecryptStream_copy(&mut self, this: Ptr<DecryptStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.DecryptStream_new(value, this.fileKey(), self.external.c.memory.get(this.algo()), self.external.c.memory.get(this.keyLength()), self.external.c.memory.get(this.objNum()), self.external.c.memory.get(this.objGen())).cast::<Stream>()
    }

    pub(crate) fn DecryptStream_new(&mut self, strA: Ptr<Stream>, fileKeyA: Ptr<u8>, algoA: u32, keyLengthA: i32, objNumA: i32, objGenA: i32) -> Ptr<DecryptStream> {
        let made: Ptr<DecryptStream> = self.external.c.memory.malloc(392).cast::<DecryptStream>();
        self.DecryptStream_init(made, strA, fileKeyA, algoA, keyLengthA, objNumA, objGenA);
        made
    }

    pub(crate) fn DecryptStream_delete(&mut self, object: Ptr<DecryptStream>) {
        if !object.is_null() {
            self.Stream_drop_virtual(object.cast::<Stream>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn DecryptStream_drop(&mut self, this: Ptr<DecryptStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 87);
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    fn rc4InitKey(&mut self, key: Ptr<u8>, keyLen: i32, state: Ptr<u8>) {
        let mut index1: u8 = 0;
        let mut index2: u8 = 0;
        let mut t: u8 = 0;
        let mut i: i32 = 0;
        i = 0;
        while i < 256 {
            self.external.c.memory.set(state.at(i), i as u8);
            i += 1;
        }
        index2 = 0;
        index1 = index2;
        i = 0;
        while i < 256 {
            index2 = (self.external.c.memory.get(key.at(index1)) as i32 + self.external.c.memory.get(state.at(i)) as i32 + index2 as i32) as u8;
            t = self.external.c.memory.get(state.at(i));
            self.external.c.memory.set(state.at(i), self.external.c.memory.get(state.at(index2)));
            self.external.c.memory.set(state.at(index2), t);
            index1 = ((index1 as i32 + 1) % keyLen) as u8;
            i += 1;
        }
    }

    fn aesKeyExpansion(&mut self, s: Ptr<DecryptAESState>, objKey: Ptr<u8>, objKeyLen: i32, decrypt: i32) {
        let mut temp: u32 = 0;
        let mut i: i32 = 0;
        let mut round: i32 = 0;
        i = 0;
        while i < 4 {
            self.external.c.memory.set(s.w().at(i), (((self.external.c.memory.get(objKey.at(4 * i)) as i32) << 24) + ((self.external.c.memory.get(objKey.at(4 * i + 1)) as i32) << 16) + ((self.external.c.memory.get(objKey.at(4 * i + 2)) as i32) << 8) + self.external.c.memory.get(objKey.at(4 * i + 3)) as i32) as u32);
            i += 1;
        }
        i = 4;
        while i < 44 {
            temp = self.external.c.memory.get(s.w().at(i - 1));
            if i & 3 == 0 {
                let value = self.rotWord(temp);
                temp = self.subWord(value) ^ self.external.c.memory.get(self.external.c.rcon.at(i / 4));
            }
            self.external.c.memory.set(s.w().at(i), self.external.c.memory.get(s.w().at(i - 4)) ^ temp);
            i += 1;
        }
        if decrypt != 0 {
            round = 1;
            while round <= 9 {
                self.invMixColumnsW(s.w().at(round * 4));
                round += 1;
            }
        }
    }

    fn aes256KeyExpansion(&mut self, s: Ptr<DecryptAES256State>, objKey: Ptr<u8>, objKeyLen: i32) {
        let mut temp: u32 = 0;
        let mut i: i32 = 0;
        let mut round: i32 = 0;
        i = 0;
        while i < 8 {
            self.external.c.memory.set(s.w().at(i), (((self.external.c.memory.get(objKey.at(4 * i)) as i32) << 24) + ((self.external.c.memory.get(objKey.at(4 * i + 1)) as i32) << 16) + ((self.external.c.memory.get(objKey.at(4 * i + 2)) as i32) << 8) + self.external.c.memory.get(objKey.at(4 * i + 3)) as i32) as u32);
            i += 1;
        }
        i = 8;
        while i < 60 {
            temp = self.external.c.memory.get(s.w().at(i - 1));
            if i & 7 == 0 {
                let value = self.rotWord(temp);
                temp = self.subWord(value) ^ self.external.c.memory.get(self.external.c.rcon.at(i / 8));
            } else if i & 7 == 4 {
                temp = self.subWord(temp);
            }
            self.external.c.memory.set(s.w().at(i), self.external.c.memory.get(s.w().at(i - 8)) ^ temp);
            i += 1;
        }
        round = 1;
        while round <= 13 {
            self.invMixColumnsW(s.w().at(round * 4));
            round += 1;
        }
    }

    fn rc4DecryptByte(&mut self, state: Ptr<u8>, x: Ptr<u8>, y: Ptr<u8>, c: u8) -> u8 {
        let mut x1: u8 = 0;
        let mut y1: u8 = 0;
        let mut tx: u8 = 0;
        let mut ty: u8 = 0;
        let value = (self.external.c.memory.get(x) as i32 + 1) as u8;
        self.external.c.memory.set(x, value);
        x1 = value;
        let value_2 = (self.external.c.memory.get(state.at(self.external.c.memory.get(x))) as i32 + self.external.c.memory.get(y) as i32) as u8;
        self.external.c.memory.set(y, value_2);
        y1 = value_2;
        tx = self.external.c.memory.get(state.at(x1));
        ty = self.external.c.memory.get(state.at(y1));
        self.external.c.memory.set(state.at(x1), ty);
        self.external.c.memory.set(state.at(y1), tx);
        (c as i32 ^ self.external.c.memory.get(state.at((tx as i32 + ty as i32) % 256)) as i32) as u8
    }

    pub(crate) fn DecryptStream_lookChar(&mut self, this: Ptr<DecryptStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let in_ = self.external.c.memory.local::<u8>(16);
        let mut c: i32 = 0;
        c = -1;
        match self.external.c.memory.get(this.algo()) as i32 {
            0 => {
                if self.external.c.memory.get(this.state().rc4().buf()) == -1 {
                    c = self.Stream_getChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
                    if c != -1 {
                        let value = self.rc4DecryptByte(this.state().rc4().state(), this.state().rc4().x(), this.state().rc4().y(), c as u8) as i32;
                        self.external.c.memory.set(this.state().rc4().buf(), value);
                    }
                }
                c = self.external.c.memory.get(this.state().rc4().buf());
            }
            1 => {
                if self.external.c.memory.get(this.state().aes().bufIdx()) == 16 {
                    if self.Stream_getBlock_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), in_.cast::<i8>(), 16) != 16 {
                        self.external.c.memory.leave(frame);
                        return -1;
                    }
                    let value_2 = i32::from(self.Stream_lookChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) == -1);
                    self.aesDecryptBlock(this.state().aes(), in_, value_2);
                }
                if self.external.c.memory.get(this.state().aes().bufIdx()) == 16 {
                    c = -1;
                } else {
                    c = self.external.c.memory.get(this.state().aes().buf().at(self.external.c.memory.get(this.state().aes().bufIdx()))) as i32;
                }
            }
            2 => {
                if self.external.c.memory.get(this.state().aes256().bufIdx()) == 16 {
                    if self.Stream_getBlock_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()), in_.cast::<i8>(), 16) != 16 {
                        self.external.c.memory.leave(frame);
                        return -1;
                    }
                    let value_3 = i32::from(self.Stream_lookChar_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str())) == -1);
                    self.aes256DecryptBlock(this.state().aes256(), in_, value_3);
                }
                if self.external.c.memory.get(this.state().aes256().bufIdx()) == 16 {
                    c = -1;
                } else {
                    c = self.external.c.memory.get(this.state().aes256().buf().at(self.external.c.memory.get(this.state().aes256().bufIdx()))) as i32;
                }
            }
            _ => {}
        }
        let result = c;
        self.external.c.memory.leave(frame);
        result
    }

    fn aesDecryptBlock(&mut self, s: Ptr<DecryptAESState>, in_: Ptr<u8>, last: i32) {
        let mut c: i32 = 0;
        let mut round: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        c = 0;
        while c < 4 {
            self.external.c.memory.set(s.state().at(c), self.external.c.memory.get(in_.at(4 * c)));
            self.external.c.memory.set(s.state().at(4 + c), self.external.c.memory.get(in_.at(4 * c + 1)));
            self.external.c.memory.set(s.state().at(8 + c), self.external.c.memory.get(in_.at(4 * c + 2)));
            self.external.c.memory.set(s.state().at(12 + c), self.external.c.memory.get(in_.at(4 * c + 3)));
            c += 1;
        }
        self.addRoundKey(s.state(), s.w().at(40));
        round = 9;
        while round >= 1 {
            self.invSubBytes(s.state());
            self.invShiftRows(s.state());
            self.invMixColumns(s.state());
            self.addRoundKey(s.state(), s.w().at(round * 4));
            round -= 1;
        }
        self.invSubBytes(s.state());
        self.invShiftRows(s.state());
        self.addRoundKey(s.state(), s.w());
        c = 0;
        while c < 4 {
            self.external.c.memory.set(s.buf().at(4 * c), (self.external.c.memory.get(s.state().at(c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c)) as i32) as u8);
            self.external.c.memory.set(s.buf().at(4 * c + 1), (self.external.c.memory.get(s.state().at(4 + c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 1)) as i32) as u8);
            self.external.c.memory.set(s.buf().at(4 * c + 2), (self.external.c.memory.get(s.state().at(8 + c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 2)) as i32) as u8);
            self.external.c.memory.set(s.buf().at(4 * c + 3), (self.external.c.memory.get(s.state().at(12 + c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 3)) as i32) as u8);
            c += 1;
        }
        i = 0;
        while i < 16 {
            self.external.c.memory.set(s.cbc().at(i), self.external.c.memory.get(in_.at(i)));
            i += 1;
        }
        self.external.c.memory.set(s.bufIdx(), 0);
        if last != 0 {
            n = self.external.c.memory.get(s.buf().at(15)) as i32;
            if n < 1 || n > 16 {
                n = 16;
            }
            i = 15;
            while i >= n {
                self.external.c.memory.set(s.buf().at(i), self.external.c.memory.get(s.buf().at(i - n)));
                i -= 1;
            }
            self.external.c.memory.set(s.bufIdx(), n);
        }
    }

    fn aes256DecryptBlock(&mut self, s: Ptr<DecryptAES256State>, in_: Ptr<u8>, last: i32) {
        let mut c: i32 = 0;
        let mut round: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        c = 0;
        while c < 4 {
            self.external.c.memory.set(s.state().at(c), self.external.c.memory.get(in_.at(4 * c)));
            self.external.c.memory.set(s.state().at(4 + c), self.external.c.memory.get(in_.at(4 * c + 1)));
            self.external.c.memory.set(s.state().at(8 + c), self.external.c.memory.get(in_.at(4 * c + 2)));
            self.external.c.memory.set(s.state().at(12 + c), self.external.c.memory.get(in_.at(4 * c + 3)));
            c += 1;
        }
        self.addRoundKey(s.state(), s.w().at(56));
        round = 13;
        while round >= 1 {
            self.invSubBytes(s.state());
            self.invShiftRows(s.state());
            self.invMixColumns(s.state());
            self.addRoundKey(s.state(), s.w().at(round * 4));
            round -= 1;
        }
        self.invSubBytes(s.state());
        self.invShiftRows(s.state());
        self.addRoundKey(s.state(), s.w());
        c = 0;
        while c < 4 {
            self.external.c.memory.set(s.buf().at(4 * c), (self.external.c.memory.get(s.state().at(c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c)) as i32) as u8);
            self.external.c.memory.set(s.buf().at(4 * c + 1), (self.external.c.memory.get(s.state().at(4 + c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 1)) as i32) as u8);
            self.external.c.memory.set(s.buf().at(4 * c + 2), (self.external.c.memory.get(s.state().at(8 + c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 2)) as i32) as u8);
            self.external.c.memory.set(s.buf().at(4 * c + 3), (self.external.c.memory.get(s.state().at(12 + c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 3)) as i32) as u8);
            c += 1;
        }
        i = 0;
        while i < 16 {
            self.external.c.memory.set(s.cbc().at(i), self.external.c.memory.get(in_.at(i)));
            i += 1;
        }
        self.external.c.memory.set(s.bufIdx(), 0);
        if last != 0 {
            n = self.external.c.memory.get(s.buf().at(15)) as i32;
            if n < 1 || n > 16 {
                n = 16;
            }
            i = 15;
            while i >= n {
                self.external.c.memory.set(s.buf().at(i), self.external.c.memory.get(s.buf().at(i - n)));
                i -= 1;
            }
            self.external.c.memory.set(s.bufIdx(), n);
        }
    }

    fn DecryptStream_init(&mut self, this: Ptr<DecryptStream>, strA: Ptr<Stream>, fileKeyA: Ptr<u8>, algoA: u32, keyLengthA: i32, objNumA: i32, objGenA: i32) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 87);
        let mut i: i32 = 0;
        self.external.c.memory.memcpy(this.fileKey().cast::<Void>(), fileKeyA.cast::<Void>(), keyLengthA as u64);
        self.external.c.memory.set(this.algo(), algoA);
        self.external.c.memory.set(this.keyLength(), keyLengthA);
        self.external.c.memory.set(this.objNum(), objNumA);
        self.external.c.memory.set(this.objGen(), objGenA);
        i = 0;
        while i < self.external.c.memory.get(this.keyLength()) {
            self.external.c.memory.set(this.objKey().at(i), self.external.c.memory.get(this.fileKey().at(i)));
            i += 1;
        }
        match self.external.c.memory.get(this.algo()) as i32 {
            0 => {
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength())), (self.external.c.memory.get(this.objNum()) & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 1), (self.external.c.memory.get(this.objNum()) >> 8 & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 2), (self.external.c.memory.get(this.objNum()) >> 16 & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 3), (self.external.c.memory.get(this.objGen()) & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 4), (self.external.c.memory.get(this.objGen()) >> 8 & 255) as u8);
                self.c_md5(this.objKey(), self.external.c.memory.get(this.keyLength()) + 5, this.objKey());
                let value = self.external.c.memory.get(this.keyLength()) + 5;
                self.external.c.memory.set(this.objKeyLength(), value);
                if value > 16 {
                    self.external.c.memory.set(this.objKeyLength(), 16);
                }
            }
            1 => {
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength())), (self.external.c.memory.get(this.objNum()) & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 1), (self.external.c.memory.get(this.objNum()) >> 8 & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 2), (self.external.c.memory.get(this.objNum()) >> 16 & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 3), (self.external.c.memory.get(this.objGen()) & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 4), (self.external.c.memory.get(this.objGen()) >> 8 & 255) as u8);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 5), 115);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 6), 65);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 7), 108);
                self.external.c.memory.set(this.objKey().at(self.external.c.memory.get(this.keyLength()) + 8), 84);
                self.c_md5(this.objKey(), self.external.c.memory.get(this.keyLength()) + 9, this.objKey());
                let value_2 = self.external.c.memory.get(this.keyLength()) + 5;
                self.external.c.memory.set(this.objKeyLength(), value_2);
                if value_2 > 16 {
                    self.external.c.memory.set(this.objKeyLength(), 16);
                }
            }
            2 => {
                self.external.c.memory.set(this.objKeyLength(), self.external.c.memory.get(this.keyLength()));
            }
            _ => {}
        }
    }

    fn rotWord(&mut self, x: u32) -> u32 {
        x << 8 & 4294967295 | x >> 24
    }

    fn subWord(&mut self, x: u32) -> u32 {
        ((self.external.c.memory.get(self.external.c.sbox.at(x >> 24)) as i32) << 24 | (self.external.c.memory.get(self.external.c.sbox.at(x >> 16 & 255)) as i32) << 16 | (self.external.c.memory.get(self.external.c.sbox.at(x >> 8 & 255)) as i32) << 8 | self.external.c.memory.get(self.external.c.sbox.at(x & 255)) as i32) as u32
    }

    fn invMixColumnsW(&mut self, w: Ptr<u32>) {
        let mut c: i32 = 0;
        let mut s0: u8 = 0;
        let mut s1: u8 = 0;
        let mut s2: u8 = 0;
        let mut s3: u8 = 0;
        c = 0;
        while c < 4 {
            s0 = (self.external.c.memory.get(w.at(c)) >> 24) as u8;
            s1 = (self.external.c.memory.get(w.at(c)) >> 16) as u8;
            s2 = (self.external.c.memory.get(w.at(c)) >> 8) as u8;
            s3 = self.external.c.memory.get(w.at(c)) as u8;
            let value = ((self.mul0e(s0) as i32 ^ self.mul0b(s1) as i32 ^ self.mul0d(s2) as i32 ^ self.mul09(s3) as i32) << 24 | (self.mul09(s0) as i32 ^ self.mul0e(s1) as i32 ^ self.mul0b(s2) as i32 ^ self.mul0d(s3) as i32) << 16 | (self.mul0d(s0) as i32 ^ self.mul09(s1) as i32 ^ self.mul0e(s2) as i32 ^ self.mul0b(s3) as i32) << 8 | self.mul0b(s0) as i32 ^ self.mul0d(s1) as i32 ^ self.mul09(s2) as i32 ^ self.mul0e(s3) as i32) as u32;
            self.external.c.memory.set(w.at(c), value);
            c += 1;
        }
    }

    fn addRoundKey(&mut self, state: Ptr<u8>, w: Ptr<u32>) {
        let mut c: i32 = 0;
        c = 0;
        while c < 4 {
            let place = state.at(c);
            self.external.c.memory.set(place, (self.external.c.memory.get(place) as i32 ^ (self.external.c.memory.get(w.at(c)) >> 24) as u8 as i32) as u8);
            let place_2 = state.at(4 + c);
            self.external.c.memory.set(place_2, (self.external.c.memory.get(place_2) as i32 ^ (self.external.c.memory.get(w.at(c)) >> 16) as u8 as i32) as u8);
            let place_3 = state.at(8 + c);
            self.external.c.memory.set(place_3, (self.external.c.memory.get(place_3) as i32 ^ (self.external.c.memory.get(w.at(c)) >> 8) as u8 as i32) as u8);
            let place_4 = state.at(12 + c);
            self.external.c.memory.set(place_4, (self.external.c.memory.get(place_4) as i32 ^ self.external.c.memory.get(w.at(c)) as u8 as i32) as u8);
            c += 1;
        }
    }

    fn invSubBytes(&mut self, state: Ptr<u8>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 16 {
            self.external.c.memory.set(state.at(i), self.external.c.memory.get(self.external.c.invSbox.at(self.external.c.memory.get(state.at(i)))));
            i += 1;
        }
    }

    fn invShiftRows(&mut self, state: Ptr<u8>) {
        let mut t: u8 = 0;
        t = self.external.c.memory.get(state.at(7));
        self.external.c.memory.set(state.at(7), self.external.c.memory.get(state.at(6)));
        self.external.c.memory.set(state.at(6), self.external.c.memory.get(state.at(5)));
        self.external.c.memory.set(state.at(5), self.external.c.memory.get(state.at(4)));
        self.external.c.memory.set(state.at(4), t);
        t = self.external.c.memory.get(state.at(8));
        self.external.c.memory.set(state.at(8), self.external.c.memory.get(state.at(10)));
        self.external.c.memory.set(state.at(10), t);
        t = self.external.c.memory.get(state.at(9));
        self.external.c.memory.set(state.at(9), self.external.c.memory.get(state.at(11)));
        self.external.c.memory.set(state.at(11), t);
        t = self.external.c.memory.get(state.at(12));
        self.external.c.memory.set(state.at(12), self.external.c.memory.get(state.at(13)));
        self.external.c.memory.set(state.at(13), self.external.c.memory.get(state.at(14)));
        self.external.c.memory.set(state.at(14), self.external.c.memory.get(state.at(15)));
        self.external.c.memory.set(state.at(15), t);
    }

    fn invMixColumns(&mut self, state: Ptr<u8>) {
        let mut c: i32 = 0;
        let mut s0: u8 = 0;
        let mut s1: u8 = 0;
        let mut s2: u8 = 0;
        let mut s3: u8 = 0;
        c = 0;
        while c < 4 {
            s0 = self.external.c.memory.get(state.at(c));
            s1 = self.external.c.memory.get(state.at(4 + c));
            s2 = self.external.c.memory.get(state.at(8 + c));
            s3 = self.external.c.memory.get(state.at(12 + c));
            let value = (self.mul0e(s0) as i32 ^ self.mul0b(s1) as i32 ^ self.mul0d(s2) as i32 ^ self.mul09(s3) as i32) as u8;
            self.external.c.memory.set(state.at(c), value);
            let value_2 = (self.mul09(s0) as i32 ^ self.mul0e(s1) as i32 ^ self.mul0b(s2) as i32 ^ self.mul0d(s3) as i32) as u8;
            self.external.c.memory.set(state.at(4 + c), value_2);
            let value_3 = (self.mul0d(s0) as i32 ^ self.mul09(s1) as i32 ^ self.mul0e(s2) as i32 ^ self.mul0b(s3) as i32) as u8;
            self.external.c.memory.set(state.at(8 + c), value_3);
            let value_4 = (self.mul0b(s0) as i32 ^ self.mul0d(s1) as i32 ^ self.mul09(s2) as i32 ^ self.mul0e(s3) as i32) as u8;
            self.external.c.memory.set(state.at(12 + c), value_4);
            c += 1;
        }
    }

    fn c_md5(&mut self, msg: Ptr<u8>, msgLen: i32, digest: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let state = self.external.c.memory.local::<MD5State>(1);
        let mut i: i32 = 0;
        if msgLen < 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.md5Start(state);
        self.md5Append(state, msg, msgLen);
        self.md5Finish(state);
        i = 0;
        while i < 16 {
            self.external.c.memory.set(digest.at(i), self.external.c.memory.get(state.digest().at(i)));
            i += 1;
        }
        self.external.c.memory.leave(frame);
    }

    fn mul0e(&mut self, s: u8) -> u8 {
        let mut s2: u8 = 0;
        let mut s4: u8 = 0;
        let mut s8: u8 = 0;
        s2 = (if s as i32 & 128 != 0 { (s as i32) << 1 ^ 27 } else { (s as i32) << 1 }) as u8;
        s4 = (if s2 as i32 & 128 != 0 { (s2 as i32) << 1 ^ 27 } else { (s2 as i32) << 1 }) as u8;
        s8 = (if s4 as i32 & 128 != 0 { (s4 as i32) << 1 ^ 27 } else { (s4 as i32) << 1 }) as u8;
        (s2 as i32 ^ s4 as i32 ^ s8 as i32) as u8
    }

    fn mul0b(&mut self, s: u8) -> u8 {
        let mut s2: u8 = 0;
        let mut s4: u8 = 0;
        let mut s8: u8 = 0;
        s2 = (if s as i32 & 128 != 0 { (s as i32) << 1 ^ 27 } else { (s as i32) << 1 }) as u8;
        s4 = (if s2 as i32 & 128 != 0 { (s2 as i32) << 1 ^ 27 } else { (s2 as i32) << 1 }) as u8;
        s8 = (if s4 as i32 & 128 != 0 { (s4 as i32) << 1 ^ 27 } else { (s4 as i32) << 1 }) as u8;
        (s as i32 ^ s2 as i32 ^ s8 as i32) as u8
    }

    fn mul0d(&mut self, s: u8) -> u8 {
        let mut s2: u8 = 0;
        let mut s4: u8 = 0;
        let mut s8: u8 = 0;
        s2 = (if s as i32 & 128 != 0 { (s as i32) << 1 ^ 27 } else { (s as i32) << 1 }) as u8;
        s4 = (if s2 as i32 & 128 != 0 { (s2 as i32) << 1 ^ 27 } else { (s2 as i32) << 1 }) as u8;
        s8 = (if s4 as i32 & 128 != 0 { (s4 as i32) << 1 ^ 27 } else { (s4 as i32) << 1 }) as u8;
        (s as i32 ^ s4 as i32 ^ s8 as i32) as u8
    }

    fn mul09(&mut self, s: u8) -> u8 {
        let mut s2: u8 = 0;
        let mut s4: u8 = 0;
        let mut s8: u8 = 0;
        s2 = (if s as i32 & 128 != 0 { (s as i32) << 1 ^ 27 } else { (s as i32) << 1 }) as u8;
        s4 = (if s2 as i32 & 128 != 0 { (s2 as i32) << 1 ^ 27 } else { (s2 as i32) << 1 }) as u8;
        s8 = (if s4 as i32 & 128 != 0 { (s4 as i32) << 1 ^ 27 } else { (s4 as i32) << 1 }) as u8;
        (s as i32 ^ s8 as i32) as u8
    }

    fn md5Start(&mut self, state: Ptr<MD5State>) {
        self.external.c.memory.set(state.a(), 1732584193);
        self.external.c.memory.set(state.b(), 4023233417);
        self.external.c.memory.set(state.c(), 2562383102);
        self.external.c.memory.set(state.d(), 271733878);
        self.external.c.memory.set(state.bufLen(), 0);
        self.external.c.memory.set(state.msgLen(), 0);
    }

    fn md5Append(&mut self, state: Ptr<MD5State>, data: Ptr<u8>, dataLen: i32) {
        let mut p: Ptr<u8> = Ptr::null();
        let mut remain: i32 = 0;
        let mut k: i32 = 0;
        p = data;
        remain = dataLen;
        while self.external.c.memory.get(state.bufLen()) + remain >= 64 {
            k = 64 - self.external.c.memory.get(state.bufLen());
            self.external.c.memory.memcpy(state.buf().at(self.external.c.memory.get(state.bufLen())).cast::<Void>(), p.cast::<Void>(), k as u64);
            self.external.c.memory.set(state.bufLen(), 64);
            self.md5ProcessBlock(state);
            p = p.at(k);
            remain -= k;
        }
        if remain > 0 {
            self.external.c.memory.memcpy(state.buf().at(self.external.c.memory.get(state.bufLen())).cast::<Void>(), p.cast::<Void>(), remain as u64);
            self.external.c.memory.set(state.bufLen(), self.external.c.memory.get(state.bufLen()) + remain);
        }
        self.external.c.memory.set(state.msgLen(), self.external.c.memory.get(state.msgLen()) + dataLen);
    }

    fn md5Finish(&mut self, state: Ptr<MD5State>) {
        let old = self.external.c.memory.get(state.bufLen());
        self.external.c.memory.set(state.bufLen(), old + 1);
        self.external.c.memory.set(state.buf().at(old), 128);
        if self.external.c.memory.get(state.bufLen()) > 56 {
            while self.external.c.memory.get(state.bufLen()) < 64 {
                let old_2 = self.external.c.memory.get(state.bufLen());
                self.external.c.memory.set(state.bufLen(), old_2 + 1);
                self.external.c.memory.set(state.buf().at(old_2), 0);
            }
            self.md5ProcessBlock(state);
        }
        while self.external.c.memory.get(state.bufLen()) < 56 {
            let old_3 = self.external.c.memory.get(state.bufLen());
            self.external.c.memory.set(state.bufLen(), old_3 + 1);
            self.external.c.memory.set(state.buf().at(old_3), 0);
        }
        self.external.c.memory.set(state.buf().at(56), (self.external.c.memory.get(state.msgLen()) << 3) as u8);
        self.external.c.memory.set(state.buf().at(57), (self.external.c.memory.get(state.msgLen()) >> 5) as u8);
        self.external.c.memory.set(state.buf().at(58), (self.external.c.memory.get(state.msgLen()) >> 13) as u8);
        self.external.c.memory.set(state.buf().at(59), (self.external.c.memory.get(state.msgLen()) >> 21) as u8);
        self.external.c.memory.set(state.buf().at(60), (self.external.c.memory.get(state.msgLen()) >> 29) as u8);
        self.external.c.memory.set(state.buf().at(61), 0);
        self.external.c.memory.set(state.buf().at(62), 0);
        self.external.c.memory.set(state.buf().at(63), 0);
        self.external.c.memory.set(state.bufLen(), 64);
        self.md5ProcessBlock(state);
        self.external.c.memory.set(state.digest(), self.external.c.memory.get(state.a()) as u8);
        self.external.c.memory.set(state.digest().at(1), (self.external.c.memory.get(state.a()) >> 8) as u8);
        self.external.c.memory.set(state.digest().at(2), (self.external.c.memory.get(state.a()) >> 16) as u8);
        self.external.c.memory.set(state.digest().at(3), (self.external.c.memory.get(state.a()) >> 24) as u8);
        self.external.c.memory.set(state.digest().at(4), self.external.c.memory.get(state.b()) as u8);
        self.external.c.memory.set(state.digest().at(5), (self.external.c.memory.get(state.b()) >> 8) as u8);
        self.external.c.memory.set(state.digest().at(6), (self.external.c.memory.get(state.b()) >> 16) as u8);
        self.external.c.memory.set(state.digest().at(7), (self.external.c.memory.get(state.b()) >> 24) as u8);
        self.external.c.memory.set(state.digest().at(8), self.external.c.memory.get(state.c()) as u8);
        self.external.c.memory.set(state.digest().at(9), (self.external.c.memory.get(state.c()) >> 8) as u8);
        self.external.c.memory.set(state.digest().at(10), (self.external.c.memory.get(state.c()) >> 16) as u8);
        self.external.c.memory.set(state.digest().at(11), (self.external.c.memory.get(state.c()) >> 24) as u8);
        self.external.c.memory.set(state.digest().at(12), self.external.c.memory.get(state.d()) as u8);
        self.external.c.memory.set(state.digest().at(13), (self.external.c.memory.get(state.d()) >> 8) as u8);
        self.external.c.memory.set(state.digest().at(14), (self.external.c.memory.get(state.d()) >> 16) as u8);
        self.external.c.memory.set(state.digest().at(15), (self.external.c.memory.get(state.d()) >> 24) as u8);
    }

    fn md5ProcessBlock(&mut self, state: Ptr<MD5State>) {
        let frame = self.external.c.memory.enter();
        let x = self.external.c.memory.local::<u64>(16);
        let mut a: u64 = 0;
        let mut b: u64 = 0;
        let mut c: u64 = 0;
        let mut d: u64 = 0;
        let mut i: i32 = 0;
        i = 0;
        while i < 16 {
            self.external.c.memory.set(x.at(i), (self.external.c.memory.get(state.buf().at(4 * i)) as i32 | (self.external.c.memory.get(state.buf().at(4 * i + 1)) as i32) << 8 | (self.external.c.memory.get(state.buf().at(4 * i + 2)) as i32) << 16 | (self.external.c.memory.get(state.buf().at(4 * i + 3)) as i32) << 24) as u64);
            i += 1;
        }
        a = self.external.c.memory.get(state.a());
        b = self.external.c.memory.get(state.b());
        c = self.external.c.memory.get(state.c());
        d = self.external.c.memory.get(state.d());
        a = self.md5Round1(a, b, c, d, self.external.c.memory.get(x), 7, 3614090360);
        d = self.md5Round1(d, a, b, c, self.external.c.memory.get(x.at(1)), 12, 3905402710);
        c = self.md5Round1(c, d, a, b, self.external.c.memory.get(x.at(2)), 17, 606105819);
        b = self.md5Round1(b, c, d, a, self.external.c.memory.get(x.at(3)), 22, 3250441966);
        a = self.md5Round1(a, b, c, d, self.external.c.memory.get(x.at(4)), 7, 4118548399);
        d = self.md5Round1(d, a, b, c, self.external.c.memory.get(x.at(5)), 12, 1200080426);
        c = self.md5Round1(c, d, a, b, self.external.c.memory.get(x.at(6)), 17, 2821735955);
        b = self.md5Round1(b, c, d, a, self.external.c.memory.get(x.at(7)), 22, 4249261313);
        a = self.md5Round1(a, b, c, d, self.external.c.memory.get(x.at(8)), 7, 1770035416);
        d = self.md5Round1(d, a, b, c, self.external.c.memory.get(x.at(9)), 12, 2336552879);
        c = self.md5Round1(c, d, a, b, self.external.c.memory.get(x.at(10)), 17, 4294925233);
        b = self.md5Round1(b, c, d, a, self.external.c.memory.get(x.at(11)), 22, 2304563134);
        a = self.md5Round1(a, b, c, d, self.external.c.memory.get(x.at(12)), 7, 1804603682);
        d = self.md5Round1(d, a, b, c, self.external.c.memory.get(x.at(13)), 12, 4254626195);
        c = self.md5Round1(c, d, a, b, self.external.c.memory.get(x.at(14)), 17, 2792965006);
        b = self.md5Round1(b, c, d, a, self.external.c.memory.get(x.at(15)), 22, 1236535329);
        a = self.md5Round2(a, b, c, d, self.external.c.memory.get(x.at(1)), 5, 4129170786);
        d = self.md5Round2(d, a, b, c, self.external.c.memory.get(x.at(6)), 9, 3225465664);
        c = self.md5Round2(c, d, a, b, self.external.c.memory.get(x.at(11)), 14, 643717713);
        b = self.md5Round2(b, c, d, a, self.external.c.memory.get(x), 20, 3921069994);
        a = self.md5Round2(a, b, c, d, self.external.c.memory.get(x.at(5)), 5, 3593408605);
        d = self.md5Round2(d, a, b, c, self.external.c.memory.get(x.at(10)), 9, 38016083);
        c = self.md5Round2(c, d, a, b, self.external.c.memory.get(x.at(15)), 14, 3634488961);
        b = self.md5Round2(b, c, d, a, self.external.c.memory.get(x.at(4)), 20, 3889429448);
        a = self.md5Round2(a, b, c, d, self.external.c.memory.get(x.at(9)), 5, 568446438);
        d = self.md5Round2(d, a, b, c, self.external.c.memory.get(x.at(14)), 9, 3275163606);
        c = self.md5Round2(c, d, a, b, self.external.c.memory.get(x.at(3)), 14, 4107603335);
        b = self.md5Round2(b, c, d, a, self.external.c.memory.get(x.at(8)), 20, 1163531501);
        a = self.md5Round2(a, b, c, d, self.external.c.memory.get(x.at(13)), 5, 2850285829);
        d = self.md5Round2(d, a, b, c, self.external.c.memory.get(x.at(2)), 9, 4243563512);
        c = self.md5Round2(c, d, a, b, self.external.c.memory.get(x.at(7)), 14, 1735328473);
        b = self.md5Round2(b, c, d, a, self.external.c.memory.get(x.at(12)), 20, 2368359562);
        a = self.md5Round3(a, b, c, d, self.external.c.memory.get(x.at(5)), 4, 4294588738);
        d = self.md5Round3(d, a, b, c, self.external.c.memory.get(x.at(8)), 11, 2272392833);
        c = self.md5Round3(c, d, a, b, self.external.c.memory.get(x.at(11)), 16, 1839030562);
        b = self.md5Round3(b, c, d, a, self.external.c.memory.get(x.at(14)), 23, 4259657740);
        a = self.md5Round3(a, b, c, d, self.external.c.memory.get(x.at(1)), 4, 2763975236);
        d = self.md5Round3(d, a, b, c, self.external.c.memory.get(x.at(4)), 11, 1272893353);
        c = self.md5Round3(c, d, a, b, self.external.c.memory.get(x.at(7)), 16, 4139469664);
        b = self.md5Round3(b, c, d, a, self.external.c.memory.get(x.at(10)), 23, 3200236656);
        a = self.md5Round3(a, b, c, d, self.external.c.memory.get(x.at(13)), 4, 681279174);
        d = self.md5Round3(d, a, b, c, self.external.c.memory.get(x), 11, 3936430074);
        c = self.md5Round3(c, d, a, b, self.external.c.memory.get(x.at(3)), 16, 3572445317);
        b = self.md5Round3(b, c, d, a, self.external.c.memory.get(x.at(6)), 23, 76029189);
        a = self.md5Round3(a, b, c, d, self.external.c.memory.get(x.at(9)), 4, 3654602809);
        d = self.md5Round3(d, a, b, c, self.external.c.memory.get(x.at(12)), 11, 3873151461);
        c = self.md5Round3(c, d, a, b, self.external.c.memory.get(x.at(15)), 16, 530742520);
        b = self.md5Round3(b, c, d, a, self.external.c.memory.get(x.at(2)), 23, 3299628645);
        a = self.md5Round4(a, b, c, d, self.external.c.memory.get(x), 6, 4096336452);
        d = self.md5Round4(d, a, b, c, self.external.c.memory.get(x.at(7)), 10, 1126891415);
        c = self.md5Round4(c, d, a, b, self.external.c.memory.get(x.at(14)), 15, 2878612391);
        b = self.md5Round4(b, c, d, a, self.external.c.memory.get(x.at(5)), 21, 4237533241);
        a = self.md5Round4(a, b, c, d, self.external.c.memory.get(x.at(12)), 6, 1700485571);
        d = self.md5Round4(d, a, b, c, self.external.c.memory.get(x.at(3)), 10, 2399980690);
        c = self.md5Round4(c, d, a, b, self.external.c.memory.get(x.at(10)), 15, 4293915773);
        b = self.md5Round4(b, c, d, a, self.external.c.memory.get(x.at(1)), 21, 2240044497);
        a = self.md5Round4(a, b, c, d, self.external.c.memory.get(x.at(8)), 6, 1873313359);
        d = self.md5Round4(d, a, b, c, self.external.c.memory.get(x.at(15)), 10, 4264355552);
        c = self.md5Round4(c, d, a, b, self.external.c.memory.get(x.at(6)), 15, 2734768916);
        b = self.md5Round4(b, c, d, a, self.external.c.memory.get(x.at(13)), 21, 1309151649);
        a = self.md5Round4(a, b, c, d, self.external.c.memory.get(x.at(4)), 6, 4149444226);
        d = self.md5Round4(d, a, b, c, self.external.c.memory.get(x.at(11)), 10, 3174756917);
        c = self.md5Round4(c, d, a, b, self.external.c.memory.get(x.at(2)), 15, 718787259);
        b = self.md5Round4(b, c, d, a, self.external.c.memory.get(x.at(9)), 21, 3951481745);
        self.external.c.memory.set(state.a(), self.external.c.memory.get(state.a()).wrapping_add(a));
        self.external.c.memory.set(state.b(), self.external.c.memory.get(state.b()).wrapping_add(b));
        self.external.c.memory.set(state.c(), self.external.c.memory.get(state.c()).wrapping_add(c));
        self.external.c.memory.set(state.d(), self.external.c.memory.get(state.d()).wrapping_add(d));
        self.external.c.memory.set(state.bufLen(), 0);
        self.external.c.memory.leave(frame);
    }

    fn md5Round1(&mut self, a: u64, b: u64, c: u64, d: u64, Xk: u64, s: i32, Ti: u64) -> u64 {
        b.wrapping_add(self.rotateLeft(a.wrapping_add(b & c | !b & d).wrapping_add(Xk).wrapping_add(Ti), s))
    }

    fn md5Round2(&mut self, a: u64, b: u64, c: u64, d: u64, Xk: u64, s: i32, Ti: u64) -> u64 {
        b.wrapping_add(self.rotateLeft(a.wrapping_add(b & d | c & !d).wrapping_add(Xk).wrapping_add(Ti), s))
    }

    fn md5Round3(&mut self, a: u64, b: u64, c: u64, d: u64, Xk: u64, s: i32, Ti: u64) -> u64 {
        b.wrapping_add(self.rotateLeft(a.wrapping_add(b ^ c ^ d).wrapping_add(Xk).wrapping_add(Ti), s))
    }

    fn md5Round4(&mut self, a: u64, b: u64, c: u64, d: u64, Xk: u64, s: i32, Ti: u64) -> u64 {
        b.wrapping_add(self.rotateLeft(a.wrapping_add(c ^ (b | !d)).wrapping_add(Xk).wrapping_add(Ti), s))
    }

    pub(crate) fn Decrypt_makeFileKey(&mut self, encVersion: i32, encRevision: i32, keyLength: i32, ownerKey: Ptr<GString>, userKey: Ptr<GString>, ownerEnc: Ptr<GString>, userEnc: Ptr<GString>, permissions: i32, fileID: Ptr<GString>, ownerPassword: Ptr<GString>, userPassword: Ptr<GString>, fileKey: Ptr<u8>, encryptMetadata: i32, ownerPasswordOk: Ptr<i32>) -> i32 {
        let frame = self.external.c.memory.enter();
        let state = self.external.c.memory.local::<DecryptAES256State>(1);
        let test = self.external.c.memory.local::<u8>(183);
        let test2 = self.external.c.memory.local::<u8>(32);
        let fState = self.external.c.memory.local::<u8>(256);
        let tmpKey = self.external.c.memory.local::<u8>(16);
        let fx = self.external.c.memory.local::<u8>(1);
        let fy = self.external.c.memory.local::<u8>(1);
        let mut userPassword2: Ptr<GString> = Ptr::null();
        let mut userPW: Ptr<i8> = Ptr::null();
        let mut len: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        self.external.c.memory.set(ownerPasswordOk, 0);
        if encRevision == 5 || encRevision == 6 {
            if !ownerPassword.is_null() {
                len = self.GString_getLength(ownerPassword);
                if len > 127 {
                    len = 127;
                }
                let value = self.GString_getCString(ownerPassword).cast::<Void>();
                self.external.c.memory.memcpy(test.cast::<Void>(), value, len as u64);
                let value_2 = self.GString_getCString(ownerKey);
                self.external.c.memory.memcpy(test.at(len).cast::<Void>(), value_2.at(32).cast::<Void>(), 8);
                let value_3 = self.GString_getCString(userKey).cast::<Void>();
                self.external.c.memory.memcpy(test.at(len).at(8).cast::<Void>(), value_3, 48);
                self.sha256(test, len + 56, test);
                if encRevision == 6 {
                    let value_4 = self.GString_getCString(ownerPassword);
                    let value_5 = self.GString_getCString(userKey);
                    self.Decrypt_r6Hash(test, 32, value_4, len, value_5);
                }
                let value_6 = self.GString_getCString(ownerKey).cast::<Void>();
                if self.external.c.memory.memcmp(test.cast::<Void>(), value_6, 32) == 0 {
                    let value_7 = self.GString_getCString(ownerPassword).cast::<Void>();
                    self.external.c.memory.memcpy(test.cast::<Void>(), value_7, len as u64);
                    let value_8 = self.GString_getCString(ownerKey);
                    self.external.c.memory.memcpy(test.at(len).cast::<Void>(), value_8.at(40).cast::<Void>(), 8);
                    let value_9 = self.GString_getCString(userKey).cast::<Void>();
                    self.external.c.memory.memcpy(test.at(len).at(8).cast::<Void>(), value_9, 48);
                    self.sha256(test, len + 56, test);
                    if encRevision == 6 {
                        let value_10 = self.GString_getCString(ownerPassword);
                        let value_11 = self.GString_getCString(userKey);
                        self.Decrypt_r6Hash(test, 32, value_10, len, value_11);
                    }
                    self.aes256KeyExpansion(state, test, 32);
                    i = 0;
                    while i < 16 {
                        self.external.c.memory.set(state.cbc().at(i), 0);
                        i += 1;
                    }
                    let value_12 = self.GString_getCString(ownerEnc).cast::<u8>();
                    self.aes256DecryptBlock(state, value_12, 0);
                    self.external.c.memory.memcpy(fileKey.cast::<Void>(), state.buf().cast::<Void>(), 16);
                    let value_13 = self.GString_getCString(ownerEnc).cast::<u8>();
                    self.aes256DecryptBlock(state, value_13.at(16), 0);
                    self.external.c.memory.memcpy(fileKey.at(16).cast::<Void>(), state.buf().cast::<Void>(), 16);
                    self.external.c.memory.set(ownerPasswordOk, 1);
                    self.external.c.memory.leave(frame);
                    return 1;
                }
            }
            if !userPassword.is_null() {
                userPW = self.GString_getCString(userPassword);
                len = self.GString_getLength(userPassword);
                if len > 127 {
                    len = 127;
                }
            } else {
                userPW = c!(b"");
                len = 0;
            }
            self.external.c.memory.memcpy(test.cast::<Void>(), userPW.cast::<Void>(), len as u64);
            let value_14 = self.GString_getCString(userKey);
            self.external.c.memory.memcpy(test.at(len).cast::<Void>(), value_14.at(32).cast::<Void>(), 8);
            self.sha256(test, len + 8, test);
            if encRevision == 6 {
                self.Decrypt_r6Hash(test, 32, userPW, len, Ptr::null());
            }
            let value_15 = self.GString_getCString(userKey).cast::<Void>();
            if self.external.c.memory.memcmp(test.cast::<Void>(), value_15, 32) == 0 {
                self.external.c.memory.memcpy(test.cast::<Void>(), userPW.cast::<Void>(), len as u64);
                let value_16 = self.GString_getCString(userKey);
                self.external.c.memory.memcpy(test.at(len).cast::<Void>(), value_16.at(40).cast::<Void>(), 8);
                self.sha256(test, len + 8, test);
                if encRevision == 6 {
                    self.Decrypt_r6Hash(test, 32, userPW, len, Ptr::null());
                }
                self.aes256KeyExpansion(state, test, 32);
                i = 0;
                while i < 16 {
                    self.external.c.memory.set(state.cbc().at(i), 0);
                    i += 1;
                }
                let value_17 = self.GString_getCString(userEnc).cast::<u8>();
                self.aes256DecryptBlock(state, value_17, 0);
                self.external.c.memory.memcpy(fileKey.cast::<Void>(), state.buf().cast::<Void>(), 16);
                let value_18 = self.GString_getCString(userEnc).cast::<u8>();
                self.aes256DecryptBlock(state, value_18.at(16), 0);
                self.external.c.memory.memcpy(fileKey.at(16).cast::<Void>(), state.buf().cast::<Void>(), 16);
                self.external.c.memory.leave(frame);
                return 1;
            }
            self.external.c.memory.leave(frame);
            return 0;
        } else {
            if !ownerPassword.is_null() {
                len = self.GString_getLength(ownerPassword);
                if len < 32 {
                    let value_19 = self.GString_getCString(ownerPassword).cast::<Void>();
                    self.external.c.memory.memcpy(test.cast::<Void>(), value_19, len as u64);
                    self.external.c.memory.memcpy(test.at(len).cast::<Void>(), self.external.c.passwordPad.cast::<Void>(), (32 - len) as u64);
                } else {
                    let value_20 = self.GString_getCString(ownerPassword).cast::<Void>();
                    self.external.c.memory.memcpy(test.cast::<Void>(), value_20, 32);
                }
                self.c_md5(test, 32, test);
                if encRevision == 3 {
                    i = 0;
                    while i < 50 {
                        self.c_md5(test, keyLength, test);
                        i += 1;
                    }
                }
                if encRevision == 2 {
                    self.rc4InitKey(test, keyLength, fState);
                    self.external.c.memory.set(fy, 0);
                    self.external.c.memory.set(fx, 0);
                    i = 0;
                    while i < 32 {
                        let value_21 = self.GString_getChar(ownerKey, i) as u8;
                        let value_22 = self.rc4DecryptByte(fState, fx, fy, value_21);
                        self.external.c.memory.set(test2.at(i), value_22);
                        i += 1;
                    }
                } else {
                    let value_23 = self.GString_getCString(ownerKey).cast::<Void>();
                    self.external.c.memory.memcpy(test2.cast::<Void>(), value_23, 32);
                    i = 19;
                    while i >= 0 {
                        j = 0;
                        while j < keyLength {
                            self.external.c.memory.set(tmpKey.at(j), (self.external.c.memory.get(test.at(j)) as i32 ^ i) as u8);
                            j += 1;
                        }
                        self.rc4InitKey(tmpKey, keyLength, fState);
                        self.external.c.memory.set(fy, 0);
                        self.external.c.memory.set(fx, 0);
                        j = 0;
                        while j < 32 {
                            let value_24 = self.rc4DecryptByte(fState, fx, fy, self.external.c.memory.get(test2.at(j)));
                            self.external.c.memory.set(test2.at(j), value_24);
                            j += 1;
                        }
                        i -= 1;
                    }
                }
                userPassword2 = self.GString_new_3(test2.cast::<i8>(), 32);
                if self.Decrypt_makeFileKey2(encVersion, encRevision, keyLength, ownerKey, userKey, permissions, fileID, userPassword2, fileKey, encryptMetadata) != 0 {
                    self.external.c.memory.set(ownerPasswordOk, 1);
                    self.GString_delete(userPassword2);
                    self.external.c.memory.leave(frame);
                    return 1;
                }
                self.GString_delete(userPassword2);
            }
            let result = self.Decrypt_makeFileKey2(encVersion, encRevision, keyLength, ownerKey, userKey, permissions, fileID, userPassword, fileKey, encryptMetadata);
            self.external.c.memory.leave(frame);
            return result;
        }
    }

    fn rotateLeft(&mut self, mut x: u64, r: i32) -> u64 {
        x &= 4294967295;
        (x << r | x >> 32 - r) & 4294967295
    }

    fn sha256(&mut self, msg: Ptr<u8>, msgLen: i32, hash_: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let blk = self.external.c.memory.local::<u8>(64);
        let H_ = self.external.c.memory.local::<u32>(8);
        let mut blkLen: i32 = 0;
        let mut i: i32 = 0;
        self.external.c.memory.set(H_, 1779033703);
        self.external.c.memory.set(H_.at(1), 3144134277);
        self.external.c.memory.set(H_.at(2), 1013904242);
        self.external.c.memory.set(H_.at(3), 2773480762);
        self.external.c.memory.set(H_.at(4), 1359893119);
        self.external.c.memory.set(H_.at(5), 2600822924);
        self.external.c.memory.set(H_.at(6), 528734635);
        self.external.c.memory.set(H_.at(7), 1541459225);
        blkLen = 0;
        i = 0;
        while i + 64 <= msgLen {
            self.sha256HashBlock(msg.at(i), H_);
            i += 64;
        }
        blkLen = msgLen - i;
        if blkLen > 0 {
            self.external.c.memory.memcpy(blk.cast::<Void>(), msg.at(i).cast::<Void>(), blkLen as u64);
        }
        let old = blkLen;
        blkLen += 1;
        self.external.c.memory.set(blk.at(old), 128);
        if blkLen > 56 {
            while blkLen < 64 {
                let old_2 = blkLen;
                blkLen += 1;
                self.external.c.memory.set(blk.at(old_2), 0);
            }
            self.sha256HashBlock(blk, H_);
            blkLen = 0;
        }
        while blkLen < 56 {
            let old_3 = blkLen;
            blkLen += 1;
            self.external.c.memory.set(blk.at(old_3), 0);
        }
        self.external.c.memory.set(blk.at(56), 0);
        self.external.c.memory.set(blk.at(57), 0);
        self.external.c.memory.set(blk.at(58), 0);
        self.external.c.memory.set(blk.at(59), 0);
        self.external.c.memory.set(blk.at(60), (msgLen >> 21) as u8);
        self.external.c.memory.set(blk.at(61), (msgLen >> 13) as u8);
        self.external.c.memory.set(blk.at(62), (msgLen >> 5) as u8);
        self.external.c.memory.set(blk.at(63), (msgLen << 3) as u8);
        self.sha256HashBlock(blk, H_);
        i = 0;
        while i < 8 {
            self.external.c.memory.set(hash_.at(i * 4), (self.external.c.memory.get(H_.at(i)) >> 24) as u8);
            self.external.c.memory.set(hash_.at(i * 4 + 1), (self.external.c.memory.get(H_.at(i)) >> 16) as u8);
            self.external.c.memory.set(hash_.at(i * 4 + 2), (self.external.c.memory.get(H_.at(i)) >> 8) as u8);
            self.external.c.memory.set(hash_.at(i * 4 + 3), self.external.c.memory.get(H_.at(i)) as u8);
            i += 1;
        }
        self.external.c.memory.leave(frame);
    }

    fn Decrypt_r6Hash(&mut self, key: Ptr<u8>, mut keyLen: i32, pwd: Ptr<i8>, pwdLen: i32, userKey: Ptr<i8>) {
        let frame = self.external.c.memory.enter();
        let key1 = self.external.c.memory.local::<u8>(15296);
        let state128 = self.external.c.memory.local::<DecryptAESState>(1);
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        i = 0;
        while true {
            self.external.c.memory.memcpy(key1.cast::<Void>(), pwd.cast::<Void>(), pwdLen as u64);
            self.external.c.memory.memcpy(key1.at(pwdLen).cast::<Void>(), key.cast::<Void>(), keyLen as u64);
            n = pwdLen + keyLen;
            if !userKey.is_null() {
                self.external.c.memory.memcpy(key1.at(pwdLen).at(keyLen).cast::<Void>(), userKey.cast::<Void>(), 48);
                n += 48;
            }
            j = 1;
            while j < 64 {
                self.external.c.memory.memcpy(key1.at(j * n).cast::<Void>(), key1.cast::<Void>(), n as u64);
                j += 1;
            }
            n *= 64;
            self.aesKeyExpansion(state128, key, 16, 0);
            j = 0;
            while j < 16 {
                self.external.c.memory.set(state128.cbc().at(j), self.external.c.memory.get(key.at(16 + j)));
                j += 1;
            }
            j = 0;
            while j < n {
                self.aesEncryptBlock(state128, key1.at(j));
                self.external.c.memory.memcpy(key1.at(j).cast::<Void>(), state128.buf().cast::<Void>(), 16);
                j += 16;
            }
            k = 0;
            j = 0;
            while j < 16 {
                k += self.external.c.memory.get(key1.at(j)) as i32 % 3;
                j += 1;
            }
            k %= 3;
            match k {
                0 => {
                    self.sha256(key1, n, key);
                    keyLen = 32;
                }
                1 => {
                    self.sha384(key1, n, key);
                    keyLen = 48;
                }
                2 => {
                    self.sha512(key1, n, key);
                    keyLen = 64;
                }
                _ => {}
            }
            i += 1;
            if i >= 64 && (self.external.c.memory.get(key1.at(n - 1)) as i32) <= i - 32 {
                break;
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn Decrypt_makeFileKey2(&mut self, encVersion: i32, encRevision: i32, keyLength: i32, ownerKey: Ptr<GString>, userKey: Ptr<GString>, permissions: i32, fileID: Ptr<GString>, userPassword: Ptr<GString>, fileKey: Ptr<u8>, encryptMetadata: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let test = self.external.c.memory.local::<u8>(32);
        let fState = self.external.c.memory.local::<u8>(256);
        let tmpKey = self.external.c.memory.local::<u8>(16);
        let fx = self.external.c.memory.local::<u8>(1);
        let fy = self.external.c.memory.local::<u8>(1);
        let mut buf: Ptr<u8> = Ptr::null();
        let mut len: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut ok: i32 = 0;
        let value = 72 + self.GString_getLength(fileID);
        buf = self.gmalloc(value).cast::<u8>();
        if !userPassword.is_null() {
            len = self.GString_getLength(userPassword);
            if len < 32 {
                let value_2 = self.GString_getCString(userPassword).cast::<Void>();
                self.external.c.memory.memcpy(buf.cast::<Void>(), value_2, len as u64);
                self.external.c.memory.memcpy(buf.at(len).cast::<Void>(), self.external.c.passwordPad.cast::<Void>(), (32 - len) as u64);
            } else {
                let value_3 = self.GString_getCString(userPassword).cast::<Void>();
                self.external.c.memory.memcpy(buf.cast::<Void>(), value_3, 32);
            }
        } else {
            self.external.c.memory.memcpy(buf.cast::<Void>(), self.external.c.passwordPad.cast::<Void>(), 32);
        }
        let value_4 = self.GString_getCString(ownerKey).cast::<Void>();
        self.external.c.memory.memcpy(buf.at(32).cast::<Void>(), value_4, 32);
        self.external.c.memory.set(buf.at(64), (permissions & 255) as u8);
        self.external.c.memory.set(buf.at(65), (permissions >> 8 & 255) as u8);
        self.external.c.memory.set(buf.at(66), (permissions >> 16 & 255) as u8);
        self.external.c.memory.set(buf.at(67), (permissions >> 24 & 255) as u8);
        let value_5 = self.GString_getCString(fileID).cast::<Void>();
        let value_6 = self.GString_getLength(fileID) as u64;
        self.external.c.memory.memcpy(buf.at(68).cast::<Void>(), value_5, value_6);
        len = 68 + self.GString_getLength(fileID);
        if encryptMetadata == 0 {
            let old = len;
            len += 1;
            self.external.c.memory.set(buf.at(old), 255);
            let old_2 = len;
            len += 1;
            self.external.c.memory.set(buf.at(old_2), 255);
            let old_3 = len;
            len += 1;
            self.external.c.memory.set(buf.at(old_3), 255);
            let old_4 = len;
            len += 1;
            self.external.c.memory.set(buf.at(old_4), 255);
        }
        self.c_md5(buf, len, fileKey);
        if encRevision == 3 {
            i = 0;
            while i < 50 {
                self.c_md5(fileKey, keyLength, fileKey);
                i += 1;
            }
        }
        if encRevision == 2 {
            self.rc4InitKey(fileKey, keyLength, fState);
            self.external.c.memory.set(fy, 0);
            self.external.c.memory.set(fx, 0);
            i = 0;
            while i < 32 {
                let value_7 = self.GString_getChar(userKey, i) as u8;
                let value_8 = self.rc4DecryptByte(fState, fx, fy, value_7);
                self.external.c.memory.set(test.at(i), value_8);
                i += 1;
            }
            ok = i32::from(self.external.c.memory.memcmp(test.cast::<Void>(), self.external.c.passwordPad.cast::<Void>(), 32) == 0);
        } else if encRevision == 3 {
            let value_9 = self.GString_getCString(userKey).cast::<Void>();
            self.external.c.memory.memcpy(test.cast::<Void>(), value_9, 32);
            i = 19;
            while i >= 0 {
                j = 0;
                while j < keyLength {
                    self.external.c.memory.set(tmpKey.at(j), (self.external.c.memory.get(fileKey.at(j)) as i32 ^ i) as u8);
                    j += 1;
                }
                self.rc4InitKey(tmpKey, keyLength, fState);
                self.external.c.memory.set(fy, 0);
                self.external.c.memory.set(fx, 0);
                j = 0;
                while j < 32 {
                    let value_10 = self.rc4DecryptByte(fState, fx, fy, self.external.c.memory.get(test.at(j)));
                    self.external.c.memory.set(test.at(j), value_10);
                    j += 1;
                }
                i -= 1;
            }
            self.external.c.memory.memcpy(buf.cast::<Void>(), self.external.c.passwordPad.cast::<Void>(), 32);
            let value_11 = self.GString_getCString(fileID).cast::<Void>();
            let value_12 = self.GString_getLength(fileID) as u64;
            self.external.c.memory.memcpy(buf.at(32).cast::<Void>(), value_11, value_12);
            let value_13 = 32 + self.GString_getLength(fileID);
            self.c_md5(buf, value_13, buf);
            ok = i32::from(self.external.c.memory.memcmp(test.cast::<Void>(), buf.cast::<Void>(), 16) == 0);
        } else {
            ok = 0;
        }
        self.gfree(buf.cast::<Void>());
        let result = ok;
        self.external.c.memory.leave(frame);
        result
    }

    fn sha256HashBlock(&mut self, blk: Ptr<u8>, H_: Ptr<u32>) {
        let frame = self.external.c.memory.enter();
        let W_ = self.external.c.memory.local::<u32>(64);
        let mut a: u32 = 0;
        let mut b: u32 = 0;
        let mut c: u32 = 0;
        let mut d: u32 = 0;
        let mut e: u32 = 0;
        let mut f: u32 = 0;
        let mut g: u32 = 0;
        let mut h: u32 = 0;
        let mut T1_: u32 = 0;
        let mut T2_: u32 = 0;
        let mut t: u32 = 0;
        t = 0;
        while t < 16 {
            self.external.c.memory.set(W_.at(t), ((self.external.c.memory.get(blk.at(t.wrapping_mul(4))) as i32) << 24 | (self.external.c.memory.get(blk.at(t.wrapping_mul(4).wrapping_add(1))) as i32) << 16 | (self.external.c.memory.get(blk.at(t.wrapping_mul(4).wrapping_add(2))) as i32) << 8 | self.external.c.memory.get(blk.at(t.wrapping_mul(4).wrapping_add(3))) as i32) as u32);
            t = t.wrapping_add(1);
        }
        t = 16;
        while t < 64 {
            let value = self.sha256sigma1(self.external.c.memory.get(W_.at(t.wrapping_sub(2)))).wrapping_add(self.external.c.memory.get(W_.at(t.wrapping_sub(7)))).wrapping_add(self.sha256sigma0(self.external.c.memory.get(W_.at(t.wrapping_sub(15))))).wrapping_add(self.external.c.memory.get(W_.at(t.wrapping_sub(16))));
            self.external.c.memory.set(W_.at(t), value);
            t = t.wrapping_add(1);
        }
        a = self.external.c.memory.get(H_);
        b = self.external.c.memory.get(H_.at(1));
        c = self.external.c.memory.get(H_.at(2));
        d = self.external.c.memory.get(H_.at(3));
        e = self.external.c.memory.get(H_.at(4));
        f = self.external.c.memory.get(H_.at(5));
        g = self.external.c.memory.get(H_.at(6));
        h = self.external.c.memory.get(H_.at(7));
        t = 0;
        while t < 64 {
            T1_ = h.wrapping_add(self.sha256Sigma1(e)).wrapping_add(self.sha256Ch(e, f, g)).wrapping_add(self.external.c.memory.get(self.external.c.sha256K.at(t))).wrapping_add(self.external.c.memory.get(W_.at(t)));
            T2_ = self.sha256Sigma0(a).wrapping_add(self.sha256Maj(a, b, c));
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(T1_);
            d = c;
            c = b;
            b = a;
            a = T1_.wrapping_add(T2_);
            t = t.wrapping_add(1);
        }
        self.external.c.memory.set(H_, self.external.c.memory.get(H_).wrapping_add(a));
        let place = H_.at(1);
        self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(b));
        let place_2 = H_.at(2);
        self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(c));
        let place_3 = H_.at(3);
        self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(d));
        let place_4 = H_.at(4);
        self.external.c.memory.set(place_4, self.external.c.memory.get(place_4).wrapping_add(e));
        let place_5 = H_.at(5);
        self.external.c.memory.set(place_5, self.external.c.memory.get(place_5).wrapping_add(f));
        let place_6 = H_.at(6);
        self.external.c.memory.set(place_6, self.external.c.memory.get(place_6).wrapping_add(g));
        let place_7 = H_.at(7);
        self.external.c.memory.set(place_7, self.external.c.memory.get(place_7).wrapping_add(h));
        self.external.c.memory.leave(frame);
    }

    fn aesEncryptBlock(&mut self, s: Ptr<DecryptAESState>, in_: Ptr<u8>) {
        let mut c: i32 = 0;
        let mut round: i32 = 0;
        c = 0;
        while c < 4 {
            self.external.c.memory.set(s.state().at(c), (self.external.c.memory.get(in_.at(4 * c)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c)) as i32) as u8);
            self.external.c.memory.set(s.state().at(4 + c), (self.external.c.memory.get(in_.at(4 * c + 1)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 1)) as i32) as u8);
            self.external.c.memory.set(s.state().at(8 + c), (self.external.c.memory.get(in_.at(4 * c + 2)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 2)) as i32) as u8);
            self.external.c.memory.set(s.state().at(12 + c), (self.external.c.memory.get(in_.at(4 * c + 3)) as i32 ^ self.external.c.memory.get(s.cbc().at(4 * c + 3)) as i32) as u8);
            c += 1;
        }
        self.addRoundKey(s.state(), s.w());
        round = 1;
        while round <= 9 {
            self.subBytes(s.state());
            self.shiftRows(s.state());
            self.mixColumns(s.state());
            self.addRoundKey(s.state(), s.w().at(round * 4));
            round += 1;
        }
        self.subBytes(s.state());
        self.shiftRows(s.state());
        self.addRoundKey(s.state(), s.w().at(40));
        c = 0;
        while c < 4 {
            let value = self.external.c.memory.get(s.state().at(c));
            self.external.c.memory.set(s.cbc().at(4 * c), value);
            self.external.c.memory.set(s.buf().at(4 * c), value);
            let value_2 = self.external.c.memory.get(s.state().at(4 + c));
            self.external.c.memory.set(s.cbc().at(4 * c + 1), value_2);
            self.external.c.memory.set(s.buf().at(4 * c + 1), value_2);
            let value_3 = self.external.c.memory.get(s.state().at(8 + c));
            self.external.c.memory.set(s.cbc().at(4 * c + 2), value_3);
            self.external.c.memory.set(s.buf().at(4 * c + 2), value_3);
            let value_4 = self.external.c.memory.get(s.state().at(12 + c));
            self.external.c.memory.set(s.cbc().at(4 * c + 3), value_4);
            self.external.c.memory.set(s.buf().at(4 * c + 3), value_4);
            c += 1;
        }
    }

    fn sha384(&mut self, msg: Ptr<u8>, msgLen: i32, hash_: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let blk = self.external.c.memory.local::<u8>(128);
        let H_ = self.external.c.memory.local::<u64>(8);
        let mut blkLen: i32 = 0;
        let mut i: i32 = 0;
        self.external.c.memory.set(H_, 14680500436340154072);
        self.external.c.memory.set(H_.at(1), 7105036623409894663);
        self.external.c.memory.set(H_.at(2), 10473403895298186519);
        self.external.c.memory.set(H_.at(3), 1526699215303891257);
        self.external.c.memory.set(H_.at(4), 7436329637833083697);
        self.external.c.memory.set(H_.at(5), 10282925794625328401);
        self.external.c.memory.set(H_.at(6), 15784041429090275239);
        self.external.c.memory.set(H_.at(7), 5167115440072839076);
        blkLen = 0;
        i = 0;
        while i + 128 <= msgLen {
            self.sha512HashBlock(msg.at(i), H_);
            i += 128;
        }
        blkLen = msgLen - i;
        if blkLen > 0 {
            self.external.c.memory.memcpy(blk.cast::<Void>(), msg.at(i).cast::<Void>(), blkLen as u64);
        }
        let old = blkLen;
        blkLen += 1;
        self.external.c.memory.set(blk.at(old), 128);
        if blkLen > 112 {
            while blkLen < 128 {
                let old_2 = blkLen;
                blkLen += 1;
                self.external.c.memory.set(blk.at(old_2), 0);
            }
            self.sha512HashBlock(blk, H_);
            blkLen = 0;
        }
        while blkLen < 112 {
            let old_3 = blkLen;
            blkLen += 1;
            self.external.c.memory.set(blk.at(old_3), 0);
        }
        self.external.c.memory.set(blk.at(112), 0);
        self.external.c.memory.set(blk.at(113), 0);
        self.external.c.memory.set(blk.at(114), 0);
        self.external.c.memory.set(blk.at(115), 0);
        self.external.c.memory.set(blk.at(116), 0);
        self.external.c.memory.set(blk.at(117), 0);
        self.external.c.memory.set(blk.at(118), 0);
        self.external.c.memory.set(blk.at(119), 0);
        self.external.c.memory.set(blk.at(120), 0);
        self.external.c.memory.set(blk.at(121), 0);
        self.external.c.memory.set(blk.at(122), 0);
        self.external.c.memory.set(blk.at(123), 0);
        self.external.c.memory.set(blk.at(124), (msgLen >> 21) as u8);
        self.external.c.memory.set(blk.at(125), (msgLen >> 13) as u8);
        self.external.c.memory.set(blk.at(126), (msgLen >> 5) as u8);
        self.external.c.memory.set(blk.at(127), (msgLen << 3) as u8);
        self.sha512HashBlock(blk, H_);
        i = 0;
        while i < 6 {
            self.external.c.memory.set(hash_.at(i * 8), (self.external.c.memory.get(H_.at(i)) >> 56) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 1), (self.external.c.memory.get(H_.at(i)) >> 48) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 2), (self.external.c.memory.get(H_.at(i)) >> 40) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 3), (self.external.c.memory.get(H_.at(i)) >> 32) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 4), (self.external.c.memory.get(H_.at(i)) >> 24) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 5), (self.external.c.memory.get(H_.at(i)) >> 16) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 6), (self.external.c.memory.get(H_.at(i)) >> 8) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 7), self.external.c.memory.get(H_.at(i)) as u8);
            i += 1;
        }
        self.external.c.memory.leave(frame);
    }

    fn sha512(&mut self, msg: Ptr<u8>, msgLen: i32, hash_: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let blk = self.external.c.memory.local::<u8>(128);
        let H_ = self.external.c.memory.local::<u64>(8);
        let mut blkLen: i32 = 0;
        let mut i: i32 = 0;
        self.external.c.memory.set(H_, 7640891576956012808);
        self.external.c.memory.set(H_.at(1), 13503953896175478587);
        self.external.c.memory.set(H_.at(2), 4354685564936845355);
        self.external.c.memory.set(H_.at(3), 11912009170470909681);
        self.external.c.memory.set(H_.at(4), 5840696475078001361);
        self.external.c.memory.set(H_.at(5), 11170449401992604703);
        self.external.c.memory.set(H_.at(6), 2270897969802886507);
        self.external.c.memory.set(H_.at(7), 6620516959819538809);
        blkLen = 0;
        i = 0;
        while i + 128 <= msgLen {
            self.sha512HashBlock(msg.at(i), H_);
            i += 128;
        }
        blkLen = msgLen - i;
        if blkLen > 0 {
            self.external.c.memory.memcpy(blk.cast::<Void>(), msg.at(i).cast::<Void>(), blkLen as u64);
        }
        let old = blkLen;
        blkLen += 1;
        self.external.c.memory.set(blk.at(old), 128);
        if blkLen > 112 {
            while blkLen < 128 {
                let old_2 = blkLen;
                blkLen += 1;
                self.external.c.memory.set(blk.at(old_2), 0);
            }
            self.sha512HashBlock(blk, H_);
            blkLen = 0;
        }
        while blkLen < 112 {
            let old_3 = blkLen;
            blkLen += 1;
            self.external.c.memory.set(blk.at(old_3), 0);
        }
        self.external.c.memory.set(blk.at(112), 0);
        self.external.c.memory.set(blk.at(113), 0);
        self.external.c.memory.set(blk.at(114), 0);
        self.external.c.memory.set(blk.at(115), 0);
        self.external.c.memory.set(blk.at(116), 0);
        self.external.c.memory.set(blk.at(117), 0);
        self.external.c.memory.set(blk.at(118), 0);
        self.external.c.memory.set(blk.at(119), 0);
        self.external.c.memory.set(blk.at(120), 0);
        self.external.c.memory.set(blk.at(121), 0);
        self.external.c.memory.set(blk.at(122), 0);
        self.external.c.memory.set(blk.at(123), 0);
        self.external.c.memory.set(blk.at(124), (msgLen >> 21) as u8);
        self.external.c.memory.set(blk.at(125), (msgLen >> 13) as u8);
        self.external.c.memory.set(blk.at(126), (msgLen >> 5) as u8);
        self.external.c.memory.set(blk.at(127), (msgLen << 3) as u8);
        self.sha512HashBlock(blk, H_);
        i = 0;
        while i < 8 {
            self.external.c.memory.set(hash_.at(i * 8), (self.external.c.memory.get(H_.at(i)) >> 56) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 1), (self.external.c.memory.get(H_.at(i)) >> 48) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 2), (self.external.c.memory.get(H_.at(i)) >> 40) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 3), (self.external.c.memory.get(H_.at(i)) >> 32) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 4), (self.external.c.memory.get(H_.at(i)) >> 24) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 5), (self.external.c.memory.get(H_.at(i)) >> 16) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 6), (self.external.c.memory.get(H_.at(i)) >> 8) as u8);
            self.external.c.memory.set(hash_.at(i * 8 + 7), self.external.c.memory.get(H_.at(i)) as u8);
            i += 1;
        }
        self.external.c.memory.leave(frame);
    }

    fn sha256sigma1(&mut self, x: u32) -> u32 {
        self.rotr(x, 17) ^ self.rotr(x, 19) ^ x >> 10
    }

    fn sha256sigma0(&mut self, x: u32) -> u32 {
        self.rotr(x, 7) ^ self.rotr(x, 18) ^ x >> 3
    }

    fn sha256Sigma1(&mut self, x: u32) -> u32 {
        self.rotr(x, 6) ^ self.rotr(x, 11) ^ self.rotr(x, 25)
    }

    fn sha256Ch(&mut self, x: u32, y: u32, z: u32) -> u32 {
        x & y ^ !x & z
    }

    fn sha256Sigma0(&mut self, x: u32) -> u32 {
        self.rotr(x, 2) ^ self.rotr(x, 13) ^ self.rotr(x, 22)
    }

    fn sha256Maj(&mut self, x: u32, y: u32, z: u32) -> u32 {
        x & y ^ x & z ^ y & z
    }

    fn subBytes(&mut self, state: Ptr<u8>) {
        let mut i: i32 = 0;
        i = 0;
        while i < 16 {
            self.external.c.memory.set(state.at(i), self.external.c.memory.get(self.external.c.sbox.at(self.external.c.memory.get(state.at(i)))));
            i += 1;
        }
    }

    fn shiftRows(&mut self, state: Ptr<u8>) {
        let mut t: u8 = 0;
        t = self.external.c.memory.get(state.at(4));
        self.external.c.memory.set(state.at(4), self.external.c.memory.get(state.at(5)));
        self.external.c.memory.set(state.at(5), self.external.c.memory.get(state.at(6)));
        self.external.c.memory.set(state.at(6), self.external.c.memory.get(state.at(7)));
        self.external.c.memory.set(state.at(7), t);
        t = self.external.c.memory.get(state.at(8));
        self.external.c.memory.set(state.at(8), self.external.c.memory.get(state.at(10)));
        self.external.c.memory.set(state.at(10), t);
        t = self.external.c.memory.get(state.at(9));
        self.external.c.memory.set(state.at(9), self.external.c.memory.get(state.at(11)));
        self.external.c.memory.set(state.at(11), t);
        t = self.external.c.memory.get(state.at(15));
        self.external.c.memory.set(state.at(15), self.external.c.memory.get(state.at(14)));
        self.external.c.memory.set(state.at(14), self.external.c.memory.get(state.at(13)));
        self.external.c.memory.set(state.at(13), self.external.c.memory.get(state.at(12)));
        self.external.c.memory.set(state.at(12), t);
    }

    fn mixColumns(&mut self, state: Ptr<u8>) {
        let mut c: i32 = 0;
        let mut s0: u8 = 0;
        let mut s1: u8 = 0;
        let mut s2: u8 = 0;
        let mut s3: u8 = 0;
        c = 0;
        while c < 4 {
            s0 = self.external.c.memory.get(state.at(c));
            s1 = self.external.c.memory.get(state.at(4 + c));
            s2 = self.external.c.memory.get(state.at(8 + c));
            s3 = self.external.c.memory.get(state.at(12 + c));
            let value = (self.mul02(s0) as i32 ^ self.mul03(s1) as i32 ^ s2 as i32 ^ s3 as i32) as u8;
            self.external.c.memory.set(state.at(c), value);
            let value_2 = (s0 as i32 ^ self.mul02(s1) as i32 ^ self.mul03(s2) as i32 ^ s3 as i32) as u8;
            self.external.c.memory.set(state.at(4 + c), value_2);
            let value_3 = (s0 as i32 ^ s1 as i32 ^ self.mul02(s2) as i32 ^ self.mul03(s3) as i32) as u8;
            self.external.c.memory.set(state.at(8 + c), value_3);
            let value_4 = (self.mul03(s0) as i32 ^ s1 as i32 ^ s2 as i32 ^ self.mul02(s3) as i32) as u8;
            self.external.c.memory.set(state.at(12 + c), value_4);
            c += 1;
        }
    }

    fn sha512HashBlock(&mut self, blk: Ptr<u8>, H_: Ptr<u64>) {
        let frame = self.external.c.memory.enter();
        let W_ = self.external.c.memory.local::<u64>(80);
        let mut a: u64 = 0;
        let mut b: u64 = 0;
        let mut c: u64 = 0;
        let mut d: u64 = 0;
        let mut e: u64 = 0;
        let mut f: u64 = 0;
        let mut g: u64 = 0;
        let mut h: u64 = 0;
        let mut T1_: u64 = 0;
        let mut T2_: u64 = 0;
        let mut t: u32 = 0;
        t = 0;
        while t < 16 {
            self.external.c.memory.set(W_.at(t), (self.external.c.memory.get(blk.at(t.wrapping_mul(8))) as u64) << 56 | (self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(1))) as u64) << 48 | (self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(2))) as u64) << 40 | (self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(3))) as u64) << 32 | (self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(4))) as u64) << 24 | (self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(5))) as u64) << 16 | (self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(6))) as u64) << 8 | self.external.c.memory.get(blk.at(t.wrapping_mul(8).wrapping_add(7))) as u64);
            t = t.wrapping_add(1);
        }
        t = 16;
        while t < 80 {
            let value = self.sha512sigma1(self.external.c.memory.get(W_.at(t.wrapping_sub(2)))).wrapping_add(self.external.c.memory.get(W_.at(t.wrapping_sub(7)))).wrapping_add(self.sha512sigma0(self.external.c.memory.get(W_.at(t.wrapping_sub(15))))).wrapping_add(self.external.c.memory.get(W_.at(t.wrapping_sub(16))));
            self.external.c.memory.set(W_.at(t), value);
            t = t.wrapping_add(1);
        }
        a = self.external.c.memory.get(H_);
        b = self.external.c.memory.get(H_.at(1));
        c = self.external.c.memory.get(H_.at(2));
        d = self.external.c.memory.get(H_.at(3));
        e = self.external.c.memory.get(H_.at(4));
        f = self.external.c.memory.get(H_.at(5));
        g = self.external.c.memory.get(H_.at(6));
        h = self.external.c.memory.get(H_.at(7));
        t = 0;
        while t < 80 {
            T1_ = h.wrapping_add(self.sha512Sigma1(e)).wrapping_add(self.sha512Ch(e, f, g)).wrapping_add(self.external.c.memory.get(self.external.c.sha512K.at(t))).wrapping_add(self.external.c.memory.get(W_.at(t)));
            T2_ = self.sha512Sigma0(a).wrapping_add(self.sha512Maj(a, b, c));
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(T1_);
            d = c;
            c = b;
            b = a;
            a = T1_.wrapping_add(T2_);
            t = t.wrapping_add(1);
        }
        self.external.c.memory.set(H_, self.external.c.memory.get(H_).wrapping_add(a));
        let place = H_.at(1);
        self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(b));
        let place_2 = H_.at(2);
        self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(c));
        let place_3 = H_.at(3);
        self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(d));
        let place_4 = H_.at(4);
        self.external.c.memory.set(place_4, self.external.c.memory.get(place_4).wrapping_add(e));
        let place_5 = H_.at(5);
        self.external.c.memory.set(place_5, self.external.c.memory.get(place_5).wrapping_add(f));
        let place_6 = H_.at(6);
        self.external.c.memory.set(place_6, self.external.c.memory.get(place_6).wrapping_add(g));
        let place_7 = H_.at(7);
        self.external.c.memory.set(place_7, self.external.c.memory.get(place_7).wrapping_add(h));
        self.external.c.memory.leave(frame);
    }

    fn rotr(&mut self, x: u32, n: u32) -> u32 {
        x >> n | x << 32_u32.wrapping_sub(n)
    }

    fn mul02(&mut self, s: u8) -> u8 {
        let mut s2: u8 = 0;
        s2 = (if s as i32 & 128 != 0 { (s as i32) << 1 ^ 27 } else { (s as i32) << 1 }) as u8;
        s2
    }

    fn mul03(&mut self, s: u8) -> u8 {
        let mut s2: u8 = 0;
        s2 = (if s as i32 & 128 != 0 { (s as i32) << 1 ^ 27 } else { (s as i32) << 1 }) as u8;
        (s as i32 ^ s2 as i32) as u8
    }

    fn sha512sigma1(&mut self, x: u64) -> u64 {
        self.rotr64(x, 19) ^ self.rotr64(x, 61) ^ x >> 6
    }

    fn sha512sigma0(&mut self, x: u64) -> u64 {
        self.rotr64(x, 1) ^ self.rotr64(x, 8) ^ x >> 7
    }

    fn sha512Sigma1(&mut self, x: u64) -> u64 {
        self.rotr64(x, 14) ^ self.rotr64(x, 18) ^ self.rotr64(x, 41)
    }

    fn sha512Ch(&mut self, x: u64, y: u64, z: u64) -> u64 {
        x & y ^ !x & z
    }

    fn sha512Sigma0(&mut self, x: u64) -> u64 {
        self.rotr64(x, 28) ^ self.rotr64(x, 34) ^ self.rotr64(x, 39)
    }

    fn sha512Maj(&mut self, x: u64, y: u64, z: u64) -> u64 {
        x & y ^ x & z ^ y & z
    }

    fn rotr64(&mut self, x: u64, n: u32) -> u64 {
        x >> n | x << 64_u32.wrapping_sub(n)
    }
}
