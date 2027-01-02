//! From `pkin`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn pkbyte(&mut self) -> i16 {
        let mut i: i16 = 0;
        i = self.xgetc(self.external.c.memory.get(self.external.c.t3_file)) as i16;
        if i as i32 == -1 {
            self.pdftex_fail(c!(b"unexpected eof in pk file"), &[]);
        }
        i
    }

    fn pkduo(&mut self) -> i32 {
        let mut i: i32 = 0;
        i = self.pkbyte() as i32;
        if i > 127 {
            i -= 256;
        }
        i = i * 256 + self.pkbyte() as i32;
        i
    }

    fn pktrio(&mut self) -> i32 {
        let mut i: i32 = 0;
        i = self.pkbyte() as i32;
        if i > 127 {
            i -= 256;
        }
        i = i * 256 + self.pkbyte() as i32;
        i = i * 256 + self.pkbyte() as i32;
        i
    }

    fn pkquad(&mut self) -> i32 {
        let mut i: i32 = 0;
        i = self.pkbyte() as i32;
        if i > 127 {
            i -= 256;
        }
        i = i * 256 + self.pkbyte() as i32;
        i = i * 256 + self.pkbyte() as i32;
        i = i * 256 + self.pkbyte() as i32;
        i
    }

    fn getnyb(&mut self) -> i16 {
        let mut temp: i32 = 0;
        if self.external.c.bitweight == 0 {
            self.external.c.bitweight = 16;
            self.external.c.inputbyte = self.pkbyte() as i32;
            temp = self.external.c.inputbyte >> 4;
        } else {
            self.external.c.bitweight = 0;
            temp = self.external.c.inputbyte & 15;
        }
        temp as i16
    }

    fn getbit(&mut self) -> i32 {
        self.external.c.bitweight >>= 1;
        if self.external.c.bitweight == 0 {
            self.external.c.inputbyte = self.pkbyte() as i32;
            self.external.c.bitweight = 128;
        }
        self.external.c.inputbyte & self.external.c.bitweight
    }

    pub(crate) fn pkpackednum(&mut self) -> i32 {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = self.getnyb() as i32;
        if i == 0 {
            loop {
                j = self.getnyb() as i32;
                i += 1;
                if j != 0 {
                    break;
                }
            }
            if i > 3 {
                return self.handlehuge(i, j);
            } else {
                while i > 0 {
                    j = j * 16 + self.getnyb() as i32;
                    i -= 1;
                }
                return j - 15 + (13 - self.external.c.dynf) * 16 + self.external.c.dynf;
            }
        } else if i <= self.external.c.dynf {
            return i;
        } else if i < 14 {
            return (i - self.external.c.dynf - 1) * 16 + self.getnyb() as i32 + self.external.c.dynf + 1;
        } else {
            if i == 14 {
                self.external.c.repeatcount = self.pkpackednum();
            } else {
                self.external.c.repeatcount = 1;
            }
            return self.call_8(self.external.c.realfunc);
        }
    }

    pub(crate) fn rest(&mut self) -> i32 {
        let mut i: i32 = 0;
        if self.external.c.pk_remainder < 0 {
            self.external.c.pk_remainder = -self.external.c.pk_remainder;
            return 0;
        } else if self.external.c.pk_remainder > 0 {
            if self.external.c.pk_remainder > 4000 {
                self.external.c.pk_remainder = 4000 - self.external.c.pk_remainder;
                return 4000;
            } else {
                i = self.external.c.pk_remainder as i32;
                self.external.c.pk_remainder = 0;
                self.external.c.realfunc = PKPACKEDNUM;
                return i;
            }
        } else {
            self.pdftex_fail(c!(b"shouldn't happen"), &[]);
            return 0;
        }
    }

    fn handlehuge(&mut self, mut i: i32, k: i32) -> i32 {
        let mut j: i64 = k as i64;
        while i != 0 {
            j = (j << 4) + self.getnyb() as i64;
            i -= 1;
        }
        self.external.c.pk_remainder = j - 15 + ((13 - self.external.c.dynf) * 16) as i64 + self.external.c.dynf as i64;
        self.external.c.realfunc = REST;
        self.rest()
    }

    fn unpack(&mut self, cd: Ptr<Chardesc>) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut word: i32 = 0;
        let mut wordweight: i32 = 0;
        let mut raster: Ptr<i32> = Ptr::null();
        let mut rowsleft: i16 = 0;
        let mut turnon: i32 = 0;
        let mut hbit: i16 = 0;
        let mut count: i32 = 0;
        let mut wordwidth: i16 = 0;
        wordwidth = ((self.external.c.memory.get(cd.cwidth()) + 15) / 16) as i16;
        i = ((2 * self.external.c.memory.get(cd.cheight())) as i64).wrapping_mul(wordwidth as i64) as i32;
        if i <= 0 {
            i = 2;
        }
        if i > self.external.c.memory.get(cd.rastersize()) {
            if !self.external.c.memory.get(cd.raster()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(cd.raster()).cast::<Void>());
            }
            self.external.c.memory.set(cd.raster(), Ptr::null());
            self.external.c.memory.set(cd.rastersize(), i);
            let value = self.external.c.memory.xmalloc((self.external.c.memory.get(cd.rastersize()) as u64).wrapping_mul(4)).cast::<i32>();
            self.external.c.memory.set(cd.raster(), value);
        }
        raster = self.external.c.memory.get(cd.raster());
        self.external.c.realfunc = PKPACKEDNUM;
        self.external.c.dynf = self.external.c.flagbyte / 16;
        turnon = self.external.c.flagbyte & 8;
        if self.external.c.dynf == 14 {
            self.external.c.bitweight = 0;
            i = 1;
            while i <= self.external.c.memory.get(cd.cheight()) {
                word = 0;
                wordweight = 32768;
                j = 1;
                while j <= self.external.c.memory.get(cd.cwidth()) {
                    if self.getbit() != 0 {
                        word += wordweight;
                    }
                    wordweight >>= 1;
                    if wordweight == 0 {
                        let old = raster;
                        raster = old.at(1);
                        self.external.c.memory.set(old, word);
                        word = 0;
                        wordweight = 32768;
                    }
                    j += 1;
                }
                if wordweight != 32768 {
                    let old_2 = raster;
                    raster = old_2.at(1);
                    self.external.c.memory.set(old_2, word);
                }
                i += 1;
            }
        } else {
            rowsleft = self.external.c.memory.get(cd.cheight()) as i16;
            hbit = self.external.c.memory.get(cd.cwidth()) as i16;
            self.external.c.repeatcount = 0;
            wordweight = 16;
            word = 0;
            self.external.c.bitweight = 0;
            while rowsleft as i32 > 0 {
                count = self.call_8(self.external.c.realfunc);
                while count != 0 {
                    if count < wordweight && count < hbit as i32 {
                        if turnon != 0 {
                            word += self.external.c.memory.get(self.external.c.gpower.at(wordweight)) - self.external.c.memory.get(self.external.c.gpower.at(wordweight - count));
                        }
                        hbit = (hbit as i32 - count) as i16;
                        wordweight -= count;
                        count = 0;
                    } else if count >= hbit as i32 && (hbit as i32) <= wordweight {
                        if turnon != 0 {
                            word += self.external.c.memory.get(self.external.c.gpower.at(wordweight)) - self.external.c.memory.get(self.external.c.gpower.at(wordweight - hbit as i32));
                        }
                        let old_3 = raster;
                        raster = old_3.at(1);
                        self.external.c.memory.set(old_3, word);
                        i = 1;
                        while i <= self.external.c.repeatcount {
                            j = 1;
                            while j <= wordwidth as i32 {
                                self.external.c.memory.set(raster, self.external.c.memory.get(raster.at(-(wordwidth as i32))));
                                raster = raster.at(1);
                                j += 1;
                            }
                            i += 1;
                        }
                        rowsleft = (rowsleft as i32 - (self.external.c.repeatcount + 1)) as i16;
                        self.external.c.repeatcount = 0;
                        word = 0;
                        wordweight = 16;
                        count -= hbit as i32;
                        hbit = self.external.c.memory.get(cd.cwidth()) as i16;
                    } else {
                        if turnon != 0 {
                            word += self.external.c.memory.get(self.external.c.gpower.at(wordweight));
                        }
                        let old_4 = raster;
                        raster = old_4.at(1);
                        self.external.c.memory.set(old_4, word);
                        word = 0;
                        count -= wordweight;
                        hbit = (hbit as i32 - wordweight) as i16;
                        wordweight = 16;
                    }
                }
                turnon = i32::from(turnon == 0);
            }
            if rowsleft as i32 != 0 || hbit as i32 != self.external.c.memory.get(cd.cwidth()) {
                self.pdftex_fail(c!(b"error while unpacking; more bits than required"), &[]);
            }
        }
    }

    pub(crate) fn readchar(&mut self, check_preamble: i32, cd: Ptr<Chardesc>) -> i32 {
        let mut i: i16 = 0;
        let mut k: i32 = 0;
        let mut length: i32 = 0;
        if check_preamble != 0 {
            if self.pkbyte() as i32 != 247 {
                self.pdftex_fail(c!(b"bad pk file, expected pre"), &[]);
            }
            if self.pkbyte() as i32 != 89 {
                self.pdftex_fail(c!(b"bad version of pk file"), &[]);
            }
            i = self.pkbyte();
            while i as i32 > 0 {
                self.pkbyte();
                i -= 1;
            }
            self.pkquad();
            k = self.pkquad();
            k = self.pkquad();
            k = self.pkquad();
        }
        while {
            self.external.c.flagbyte = self.pkbyte() as i32;
            self.external.c.flagbyte != 245
        } {
            if self.external.c.flagbyte < 240 {
                match self.external.c.flagbyte & 7 {
                    0 | 1 | 2 | 3 => {
                        length = (self.external.c.flagbyte & 7) * 256 + self.pkbyte() as i32 - 3;
                        let value = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.charcode(), value);
                        self.pktrio();
                        let value_2 = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.xescape(), value_2);
                        let value_3 = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.cwidth(), value_3);
                        let value_4 = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.cheight(), value_4);
                        let value_5 = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.xoff(), value_5);
                        let value_6 = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.yoff(), value_6);
                        if self.external.c.memory.get(cd.xoff()) > 127 {
                            self.external.c.memory.set(cd.xoff(), self.external.c.memory.get(cd.xoff()) - 256);
                        }
                        if self.external.c.memory.get(cd.yoff()) > 127 {
                            self.external.c.memory.set(cd.yoff(), self.external.c.memory.get(cd.yoff()) - 256);
                        }
                    }
                    4 | 5 | 6 => {
                        length = ((self.external.c.flagbyte & 3) as i64).wrapping_mul(65536).wrapping_add((self.pkbyte() as i64).wrapping_mul(256)) as i32;
                        length = ((length + self.pkbyte() as i32) as i64 - 4) as i32;
                        let value_7 = self.pkbyte() as i32;
                        self.external.c.memory.set(cd.charcode(), value_7);
                        self.pktrio();
                        let value_8 = self.pkduo();
                        self.external.c.memory.set(cd.xescape(), value_8);
                        let value_9 = self.pkduo();
                        self.external.c.memory.set(cd.cwidth(), value_9);
                        let value_10 = self.pkduo();
                        self.external.c.memory.set(cd.cheight(), value_10);
                        let value_11 = self.pkduo();
                        self.external.c.memory.set(cd.xoff(), value_11);
                        let value_12 = self.pkduo();
                        self.external.c.memory.set(cd.yoff(), value_12);
                    }
                    7 => {
                        length = (self.pkquad() as i64 - 9) as i32;
                        let value_13 = self.pkquad();
                        self.external.c.memory.set(cd.charcode(), value_13);
                        self.pkquad();
                        let value_14 = self.pkquad();
                        self.external.c.memory.set(cd.xescape(), value_14);
                        k = self.pkquad();
                        let value_15 = self.pkquad();
                        self.external.c.memory.set(cd.cwidth(), value_15);
                        let value_16 = self.pkquad();
                        self.external.c.memory.set(cd.cheight(), value_16);
                        let value_17 = self.pkquad();
                        self.external.c.memory.set(cd.xoff(), value_17);
                        let value_18 = self.pkquad();
                        self.external.c.memory.set(cd.yoff(), value_18);
                    }
                    _ => {}
                }
                if length <= 0 {
                    self.pdftex_fail(c!(b"packet length (%i) too small"), &[length.into()]);
                }
                self.unpack(cd);
                return 1;
            } else {
                k = 0;
                'select: {
                    let entry = match self.external.c.flagbyte {
                        243 => 0,
                        242 => 1,
                        241 => 2,
                        240 => 3,
                        244 => 4,
                        246 => 5,
                        _ => 6,
                    };
                    if entry <= 0 {
                        k = self.pkbyte() as i32;
                        if k > 127 {
                            k -= 256;
                        }
                    }
                    if entry <= 1 {
                        k = k * 256 + self.pkbyte() as i32;
                    }
                    if entry <= 2 {
                        k = k * 256 + self.pkbyte() as i32;
                    }
                    if entry <= 3 {
                        k = k * 256 + self.pkbyte() as i32;
                        while {
                            let old = k;
                            k -= 1;
                            old > 0
                        } {
                            i = self.pkbyte();
                        }
                        break 'select;
                    }
                    if entry <= 4 {
                        k = self.pkquad();
                        break 'select;
                    }
                    if entry <= 5 {
                        break 'select;
                    }
                    if entry <= 6 {
                        self.pdftex_fail(c!(b"unexpected command (%i)"), &[self.external.c.flagbyte.into()]);
                    }
                }
            }
        }
        0
    }
}
