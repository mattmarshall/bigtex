//! From `pngtrans`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_set_interlace_handling(&mut self, png_ptr: Ptr<PngStructDef>) -> i32 {
        if !png_ptr.is_null() && self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 {
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) | 2);
            return 7;
        }
        1
    }

    pub(crate) fn png_do_invert(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.color_type()) as i32 == 0 {
            let mut rp: Ptr<u8> = row;
            let mut i: u64 = 0;
            let istop: u64 = self.external.c.memory.get(row_info.rowbytes());
            i = 0;
            while i < istop {
                self.external.c.memory.set(rp, !(self.external.c.memory.get(rp) as i32) as u8);
                rp = rp.at(1);
                i = i.wrapping_add(1);
            }
        } else if self.external.c.memory.get(row_info.color_type()) as i32 == 4 && self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
            let mut rp: Ptr<u8> = row;
            let mut i: u64 = 0;
            let istop: u64 = self.external.c.memory.get(row_info.rowbytes());
            i = 0;
            while i < istop {
                self.external.c.memory.set(rp, !(self.external.c.memory.get(rp) as i32) as u8);
                rp = rp.at(2);
                i = i.wrapping_add(2);
            }
        } else if self.external.c.memory.get(row_info.color_type()) as i32 == 4 && self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
            let mut rp: Ptr<u8> = row;
            let mut i: u64 = 0;
            let istop: u64 = self.external.c.memory.get(row_info.rowbytes());
            i = 0;
            while i < istop {
                self.external.c.memory.set(rp, !(self.external.c.memory.get(rp) as i32) as u8);
                self.external.c.memory.set(rp.at(1), !(self.external.c.memory.get(rp.at(1)) as i32) as u8);
                rp = rp.at(4);
                i = i.wrapping_add(4);
            }
        }
    }

    pub(crate) fn png_do_swap(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
            let mut rp: Ptr<u8> = row;
            let mut i: u32 = 0;
            let istop: u32 = self.external.c.memory.get(row_info.width()).wrapping_mul(self.external.c.memory.get(row_info.channels()) as u32);
            i = 0;
            while i < istop {
                let t: u8 = self.external.c.memory.get(rp);
                self.external.c.memory.set(rp, self.external.c.memory.get(rp.at(1)));
                self.external.c.memory.set(rp.at(1), t);
                i = i.wrapping_add(1);
                rp = rp.at(2);
            }
        }
    }

    pub(crate) fn png_do_packswap(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if (self.external.c.memory.get(row_info.bit_depth()) as i32) < 8 {
            let mut rp: Ptr<u8> = Ptr::null();
            let mut end: Ptr<u8> = Ptr::null();
            let mut table: Ptr<u8> = Ptr::null();
            end = row.at(self.external.c.memory.get(row_info.rowbytes()));
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 1 {
                table = self.external.c.onebppswaptable;
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 2 {
                table = self.external.c.twobppswaptable;
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 4 {
                table = self.external.c.fourbppswaptable;
            } else {
                return;
            }
            rp = row;
            while rp < end {
                self.external.c.memory.set(rp, self.external.c.memory.get(table.at(self.external.c.memory.get(rp))));
                rp = rp.at(1);
            }
        }
    }

    pub(crate) fn png_do_strip_channel(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, at_start: i32) {
        let mut sp: Ptr<u8> = row;
        let mut dp: Ptr<u8> = row;
        let ep: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
        if self.external.c.memory.get(row_info.channels()) as i32 == 2 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                if at_start != 0 {
                    sp = sp.at(1);
                } else {
                    sp = sp.at(2);
                    dp = dp.at(1);
                }
                while sp < ep {
                    let old = dp;
                    dp = old.at(1);
                    self.external.c.memory.set(old, self.external.c.memory.get(sp));
                    sp = sp.at(2);
                }
                self.external.c.memory.set(row_info.pixel_depth(), 8);
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                if at_start != 0 {
                    sp = sp.at(2);
                } else {
                    sp = sp.at(4);
                    dp = dp.at(2);
                }
                while sp < ep {
                    let old_2 = sp;
                    sp = old_2.at(1);
                    let old_3 = dp;
                    dp = old_3.at(1);
                    self.external.c.memory.set(old_3, self.external.c.memory.get(old_2));
                    let old_4 = dp;
                    dp = old_4.at(1);
                    self.external.c.memory.set(old_4, self.external.c.memory.get(sp));
                    sp = sp.at(3);
                }
                self.external.c.memory.set(row_info.pixel_depth(), 16);
            } else {
                return;
            }
            self.external.c.memory.set(row_info.channels(), 1);
            if self.external.c.memory.get(row_info.color_type()) as i32 == 4 {
                self.external.c.memory.set(row_info.color_type(), 0);
            }
        } else if self.external.c.memory.get(row_info.channels()) as i32 == 4 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                if at_start != 0 {
                    sp = sp.at(1);
                } else {
                    sp = sp.at(4);
                    dp = dp.at(3);
                }
                while sp < ep {
                    let old_5 = sp;
                    sp = old_5.at(1);
                    let old_6 = dp;
                    dp = old_6.at(1);
                    self.external.c.memory.set(old_6, self.external.c.memory.get(old_5));
                    let old_7 = sp;
                    sp = old_7.at(1);
                    let old_8 = dp;
                    dp = old_8.at(1);
                    self.external.c.memory.set(old_8, self.external.c.memory.get(old_7));
                    let old_9 = dp;
                    dp = old_9.at(1);
                    self.external.c.memory.set(old_9, self.external.c.memory.get(sp));
                    sp = sp.at(2);
                }
                self.external.c.memory.set(row_info.pixel_depth(), 24);
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                if at_start != 0 {
                    sp = sp.at(2);
                } else {
                    sp = sp.at(8);
                    dp = dp.at(6);
                }
                while sp < ep {
                    let old_10 = sp;
                    sp = old_10.at(1);
                    let old_11 = dp;
                    dp = old_11.at(1);
                    self.external.c.memory.set(old_11, self.external.c.memory.get(old_10));
                    let old_12 = sp;
                    sp = old_12.at(1);
                    let old_13 = dp;
                    dp = old_13.at(1);
                    self.external.c.memory.set(old_13, self.external.c.memory.get(old_12));
                    let old_14 = sp;
                    sp = old_14.at(1);
                    let old_15 = dp;
                    dp = old_15.at(1);
                    self.external.c.memory.set(old_15, self.external.c.memory.get(old_14));
                    let old_16 = sp;
                    sp = old_16.at(1);
                    let old_17 = dp;
                    dp = old_17.at(1);
                    self.external.c.memory.set(old_17, self.external.c.memory.get(old_16));
                    let old_18 = sp;
                    sp = old_18.at(1);
                    let old_19 = dp;
                    dp = old_19.at(1);
                    self.external.c.memory.set(old_19, self.external.c.memory.get(old_18));
                    let old_20 = dp;
                    dp = old_20.at(1);
                    self.external.c.memory.set(old_20, self.external.c.memory.get(sp));
                    sp = sp.at(3);
                }
                self.external.c.memory.set(row_info.pixel_depth(), 48);
            } else {
                return;
            }
            self.external.c.memory.set(row_info.channels(), 3);
            if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
                self.external.c.memory.set(row_info.color_type(), 2);
            }
        } else {
            return;
        }
        self.external.c.memory.set(row_info.rowbytes(), dp.since(row) as u64);
    }

    pub(crate) fn png_do_bgr(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.color_type()) as i32 & 2 != 0 {
            let row_width: u32 = self.external.c.memory.get(row_info.width());
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                if self.external.c.memory.get(row_info.color_type()) as i32 == 2 {
                    let mut rp: Ptr<u8> = Ptr::null();
                    let mut i: u32 = 0;
                    i = 0;
                    rp = row;
                    while i < row_width {
                        let save: u8 = self.external.c.memory.get(rp);
                        self.external.c.memory.set(rp, self.external.c.memory.get(rp.at(2)));
                        self.external.c.memory.set(rp.at(2), save);
                        i = i.wrapping_add(1);
                        rp = rp.at(3);
                    }
                } else if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
                    let mut rp: Ptr<u8> = Ptr::null();
                    let mut i: u32 = 0;
                    i = 0;
                    rp = row;
                    while i < row_width {
                        let save: u8 = self.external.c.memory.get(rp);
                        self.external.c.memory.set(rp, self.external.c.memory.get(rp.at(2)));
                        self.external.c.memory.set(rp.at(2), save);
                        i = i.wrapping_add(1);
                        rp = rp.at(4);
                    }
                }
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                if self.external.c.memory.get(row_info.color_type()) as i32 == 2 {
                    let mut rp: Ptr<u8> = Ptr::null();
                    let mut i: u32 = 0;
                    i = 0;
                    rp = row;
                    while i < row_width {
                        let mut save: u8 = self.external.c.memory.get(rp);
                        self.external.c.memory.set(rp, self.external.c.memory.get(rp.at(4)));
                        self.external.c.memory.set(rp.at(4), save);
                        save = self.external.c.memory.get(rp.at(1));
                        self.external.c.memory.set(rp.at(1), self.external.c.memory.get(rp.at(5)));
                        self.external.c.memory.set(rp.at(5), save);
                        i = i.wrapping_add(1);
                        rp = rp.at(6);
                    }
                } else if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
                    let mut rp: Ptr<u8> = Ptr::null();
                    let mut i: u32 = 0;
                    i = 0;
                    rp = row;
                    while i < row_width {
                        let mut save: u8 = self.external.c.memory.get(rp);
                        self.external.c.memory.set(rp, self.external.c.memory.get(rp.at(4)));
                        self.external.c.memory.set(rp.at(4), save);
                        save = self.external.c.memory.get(rp.at(1));
                        self.external.c.memory.set(rp.at(1), self.external.c.memory.get(rp.at(5)));
                        self.external.c.memory.set(rp.at(5), save);
                        i = i.wrapping_add(1);
                        rp = rp.at(8);
                    }
                }
            }
        }
    }

    pub(crate) fn png_do_check_palette_indexes(&mut self, png_ptr: Ptr<PngStructDef>, row_info: Ptr<PngRowInfoStruct>) {
        if (self.external.c.memory.get(png_ptr.num_palette()) as i32) < 1_i32 << self.external.c.memory.get(row_info.bit_depth()) as i32 && self.external.c.memory.get(png_ptr.num_palette()) as i32 > 0 {
            let mut padding: i32 = (8_u32.wrapping_sub((self.external.c.memory.get(row_info.pixel_depth()) as u32).wrapping_mul(self.external.c.memory.get(row_info.width()) % 8) % 8) % 8) as i32;
            let mut rp: Ptr<u8> = self.external.c.memory.get(png_ptr.row_buf()).at(self.external.c.memory.get(row_info.rowbytes())).at(-1);
            'select: {
                match self.external.c.memory.get(row_info.bit_depth()) as i32 {
                    1 => {
                        {
                            while rp > self.external.c.memory.get(png_ptr.row_buf()) {
                                if self.external.c.memory.get(rp) as i32 >> padding != 0 {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), 1);
                                }
                                padding = 0;
                                rp = rp.at(-1);
                            }
                            break 'select;
                        }
                    }
                    2 => {
                        {
                            while rp > self.external.c.memory.get(png_ptr.row_buf()) {
                                let mut i: i32 = self.external.c.memory.get(rp) as i32 >> padding & 3;
                                if i > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), i);
                                }
                                i = self.external.c.memory.get(rp) as i32 >> padding >> 2 & 3;
                                if i > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), i);
                                }
                                i = self.external.c.memory.get(rp) as i32 >> padding >> 4 & 3;
                                if i > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), i);
                                }
                                i = self.external.c.memory.get(rp) as i32 >> padding >> 6 & 3;
                                if i > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), i);
                                }
                                padding = 0;
                                rp = rp.at(-1);
                            }
                            break 'select;
                        }
                    }
                    4 => {
                        {
                            while rp > self.external.c.memory.get(png_ptr.row_buf()) {
                                let mut i: i32 = self.external.c.memory.get(rp) as i32 >> padding & 15;
                                if i > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), i);
                                }
                                i = self.external.c.memory.get(rp) as i32 >> padding >> 4 & 15;
                                if i > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), i);
                                }
                                padding = 0;
                                rp = rp.at(-1);
                            }
                            break 'select;
                        }
                    }
                    8 => {
                        {
                            while rp > self.external.c.memory.get(png_ptr.row_buf()) {
                                if self.external.c.memory.get(rp) as i32 > self.external.c.memory.get(png_ptr.num_palette_max()) {
                                    self.external.c.memory.set(png_ptr.num_palette_max(), self.external.c.memory.get(rp) as i32);
                                }
                                rp = rp.at(-1);
                            }
                            break 'select;
                        }
                    }
                    _ => {

                    }
                }
            }
        }
    }
}
