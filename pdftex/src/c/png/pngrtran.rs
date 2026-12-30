//! From `pngrtran`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn png_rtran_ok(&mut self, png_ptr: Ptr<PngStructDef>, need_IHDR: i32) -> i32 {
        if !png_ptr.is_null() {
            if self.external.c.memory.get(png_ptr.flags()) & 64 != 0 {
                self.png_app_error(png_ptr, c!(b"invalid after png_start_read_image or png_read_update_info"));
            } else if need_IHDR != 0 && self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
                self.png_app_error(png_ptr, c!(b"invalid before the PNG header has been read"));
            } else {
                self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 16384);
                return 1;
            }
        }
        0
    }

    pub(crate) fn png_set_strip_16(&mut self, png_ptr: Ptr<PngStructDef>) {
        if self.png_rtran_ok(png_ptr, 0) == 0 {
            return;
        }
        self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) | 1024);
    }

    pub(crate) fn png_set_strip_alpha(&mut self, png_ptr: Ptr<PngStructDef>) {
        if self.png_rtran_ok(png_ptr, 0) == 0 {
            return;
        }
        self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) | 262144);
    }

    fn translate_gamma_flags(&mut self, png_ptr: Ptr<PngStructDef>, mut output_gamma: i32, is_screen: i32) -> i32 {
        if output_gamma == -1 || output_gamma == -100000 {
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 4096);
            if is_screen != 0 {
                output_gamma = 220000;
            } else {
                output_gamma = 45455;
            }
        } else if output_gamma == -2 || output_gamma == -50000 {
            if is_screen != 0 {
                output_gamma = 151724;
            } else {
                output_gamma = 65909;
            }
        }
        output_gamma
    }

    fn convert_gamma_value(&mut self, png_ptr: Ptr<PngStructDef>, mut output_gamma: f64) -> i32 {
        if output_gamma > 0.0 && output_gamma < 128.0 {
            output_gamma *= 100000.0;
        }
        output_gamma = (output_gamma + 0.5).floor();
        if output_gamma > 2147483647.0 || output_gamma < -2147483647.0 {
            self.png_fixed_error(png_ptr, c!(b"gamma value"));
        }
        output_gamma as i32
    }

    fn png_set_gamma_fixed(&mut self, png_ptr: Ptr<PngStructDef>, mut scrn_gamma: i32, mut file_gamma: i32) {
        if self.png_rtran_ok(png_ptr, 0) == 0 {
            return;
        }
        scrn_gamma = self.translate_gamma_flags(png_ptr, scrn_gamma, 1);
        file_gamma = self.translate_gamma_flags(png_ptr, file_gamma, 0);
        if file_gamma <= 0 {
            self.png_error(png_ptr, c!(b"invalid file gamma in png_set_gamma"));
        }
        if scrn_gamma <= 0 {
            self.png_error(png_ptr, c!(b"invalid screen gamma in png_set_gamma"));
        }
        self.external.c.memory.set(png_ptr.colorspace().gamma(), file_gamma);
        self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 1) as u16);
        self.external.c.memory.set(png_ptr.screen_gamma(), scrn_gamma);
    }

    pub(crate) fn png_set_gamma(&mut self, png_ptr: Ptr<PngStructDef>, scrn_gamma: f64, file_gamma: f64) {
        let value = self.convert_gamma_value(png_ptr, scrn_gamma);
        let value_2 = self.convert_gamma_value(png_ptr, file_gamma);
        self.png_set_gamma_fixed(png_ptr, value, value_2);
    }

    pub(crate) fn png_set_tRNS_to_alpha(&mut self, png_ptr: Ptr<PngStructDef>) {
        if self.png_rtran_ok(png_ptr, 0) == 0 {
            return;
        }
        self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) | 33558528);
    }

    fn png_gamma_threshold(&mut self, screen_gamma: i32, file_gamma: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let gtest = self.external.c.memory.local::<i32>(1);
        let result = i32::from(self.png_muldiv(gtest, screen_gamma, file_gamma, 100000) == 0 || self.png_gamma_significant(self.external.c.memory.get(gtest)) != 0);
        self.external.c.memory.leave(frame);
        result
    }

    fn png_init_palette_transformations(&mut self, png_ptr: Ptr<PngStructDef>) {
        let mut input_has_alpha: i32 = 0;
        let mut input_has_transparency: i32 = 0;
        if self.external.c.memory.get(png_ptr.num_trans()) as i32 > 0 {
            let mut i: i32 = 0;
            i = 0;
            'repeat: while i < self.external.c.memory.get(png_ptr.num_trans()) as i32 {
                'step: {
                    if self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32 == 255 {
                        break 'step;
                    } else if self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32 == 0 {
                        input_has_transparency = 1;
                    } else {
                        input_has_transparency = 1;
                        input_has_alpha = 1;
                        break 'repeat;
                    }
                }
                i += 1;
            }
        }
        if input_has_alpha == 0 {
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4286578687);
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) & 4294959103);
            if input_has_transparency == 0 {
                self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294966911);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 256 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 {
            {
                self.external.c.memory.set(png_ptr.background().red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(self.external.c.memory.get(png_ptr.background().index())).red()) as u16);
                self.external.c.memory.set(png_ptr.background().green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(self.external.c.memory.get(png_ptr.background().index())).green()) as u16);
                self.external.c.memory.set(png_ptr.background().blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(self.external.c.memory.get(png_ptr.background().index())).blue()) as u16);
                if self.external.c.memory.get(png_ptr.transformations()) & 524288 != 0 {
                    if self.external.c.memory.get(png_ptr.transformations()) & 33554432 == 0 {
                        let mut i: i32 = 0;
                        let istop: i32 = self.external.c.memory.get(png_ptr.num_trans()) as i32;
                        i = 0;
                        while i < istop {
                            self.external.c.memory.set(self.external.c.memory.get(png_ptr.trans_alpha()).at(i), (255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32) as u8);
                            i += 1;
                        }
                    }
                }
            }
        }
    }

    fn png_init_rgb_transformations(&mut self, png_ptr: Ptr<PngStructDef>) {
        let input_has_alpha: i32 = i32::from(self.external.c.memory.get(png_ptr.color_type()) as i32 & 4 != 0);
        let input_has_transparency: i32 = i32::from(self.external.c.memory.get(png_ptr.num_trans()) as i32 > 0);
        if input_has_alpha == 0 {
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4286578687);
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) & 4294959103);
            if input_has_transparency == 0 {
                self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294966911);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 256 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 && self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 == 0 {
            {
                let mut gray: i32 = self.external.c.memory.get(png_ptr.background().gray()) as i32;
                let mut trans_gray: i32 = self.external.c.memory.get(png_ptr.trans_color().gray()) as i32;
                match self.external.c.memory.get(png_ptr.bit_depth()) as i32 {
                    1 => {
                        gray *= 255;
                        trans_gray *= 255;
                    }
                    2 => {
                        gray *= 85;
                        trans_gray *= 85;
                    }
                    4 => {
                        gray *= 17;
                        trans_gray *= 17;
                    }
                    _ => {

                    }
                }
                let value = gray as u16;
                self.external.c.memory.set(png_ptr.background().blue(), value);
                let value_2 = value;
                self.external.c.memory.set(png_ptr.background().green(), value_2);
                self.external.c.memory.set(png_ptr.background().red(), value_2);
                if self.external.c.memory.get(png_ptr.transformations()) & 33554432 == 0 {
                    let value_3 = trans_gray as u16;
                    self.external.c.memory.set(png_ptr.trans_color().blue(), value_3);
                    let value_4 = value_3;
                    self.external.c.memory.set(png_ptr.trans_color().green(), value_4);
                    self.external.c.memory.set(png_ptr.trans_color().red(), value_4);
                }
            }
        }
    }

    pub(crate) fn png_init_read_transformations(&mut self, png_ptr: Ptr<PngStructDef>) {
        let frame = self.external.c.memory.enter();
        let back = self.external.c.memory.local::<PngColorStruct>(1);
        let back_1 = self.external.c.memory.local::<PngColorStruct>(1);
        let back_2 = self.external.c.memory.local::<PngColorStruct>(1);
        {
            let mut gamma_correction: i32 = 0;
            if self.external.c.memory.get(png_ptr.colorspace().gamma()) != 0 {
                if self.external.c.memory.get(png_ptr.screen_gamma()) != 0 {
                    gamma_correction = self.png_gamma_threshold(self.external.c.memory.get(png_ptr.colorspace().gamma()), self.external.c.memory.get(png_ptr.screen_gamma()));
                } else {
                    let value = self.png_reciprocal(self.external.c.memory.get(png_ptr.colorspace().gamma()));
                    self.external.c.memory.set(png_ptr.screen_gamma(), value);
                }
            } else if self.external.c.memory.get(png_ptr.screen_gamma()) != 0 {
                let value_2 = self.png_reciprocal(self.external.c.memory.get(png_ptr.screen_gamma()));
                self.external.c.memory.set(png_ptr.colorspace().gamma(), value_2);
            } else {
                self.external.c.memory.set(png_ptr.colorspace().gamma(), 100000);
                self.external.c.memory.set(png_ptr.screen_gamma(), 100000);
            }
            self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 1) as u16);
            if gamma_correction != 0 {
                self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) | 8192);
            } else {
                self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294959103);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 262144 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 128 == 0 {
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4253023999);
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) & 4294959103);
            self.external.c.memory.set(png_ptr.num_trans(), 0);
        }
        if self.png_gamma_significant(self.external.c.memory.get(png_ptr.screen_gamma())) == 0 {
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4286578687);
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) & 4294959103);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 6291456 != 0 {
            self.png_colorspace_set_rgb_coefficients(png_ptr);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 256 != 0 {
            if self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 == 0 {
                self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 2048);
            }
        } else if self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 {
            if self.external.c.memory.get(png_ptr.transformations()) & 16384 != 0 {
                if self.external.c.memory.get(png_ptr.background().red()) as i32 == self.external.c.memory.get(png_ptr.background().green()) as i32 && self.external.c.memory.get(png_ptr.background().red()) as i32 == self.external.c.memory.get(png_ptr.background().blue()) as i32 {
                    self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 2048);
                    self.external.c.memory.set(png_ptr.background().gray(), self.external.c.memory.get(png_ptr.background().red()));
                }
            }
        }
        if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            self.png_init_palette_transformations(png_ptr);
        } else {
            self.png_init_rgb_transformations(png_ptr);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 512 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 256 == 0 && self.external.c.memory.get(png_ptr.bit_depth()) as i32 != 16 {
            self.external.c.memory.set(png_ptr.background().red(), ((self.external.c.memory.get(png_ptr.background().red()) as u32).wrapping_mul(255).wrapping_add(32895) >> 16) as u16);
            self.external.c.memory.set(png_ptr.background().green(), ((self.external.c.memory.get(png_ptr.background().green()) as u32).wrapping_mul(255).wrapping_add(32895) >> 16) as u16);
            self.external.c.memory.set(png_ptr.background().blue(), ((self.external.c.memory.get(png_ptr.background().blue()) as u32).wrapping_mul(255).wrapping_add(32895) >> 16) as u16);
            self.external.c.memory.set(png_ptr.background().gray(), ((self.external.c.memory.get(png_ptr.background().gray()) as u32).wrapping_mul(255).wrapping_add(32895) >> 16) as u16);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 67109888 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 256 == 0 && self.external.c.memory.get(png_ptr.bit_depth()) as i32 == 16 {
            self.external.c.memory.set(png_ptr.background().red(), (self.external.c.memory.get(png_ptr.background().red()) as i32).wrapping_mul(257) as u16);
            self.external.c.memory.set(png_ptr.background().green(), (self.external.c.memory.get(png_ptr.background().green()) as i32).wrapping_mul(257) as u16);
            self.external.c.memory.set(png_ptr.background().blue(), (self.external.c.memory.get(png_ptr.background().blue()) as i32).wrapping_mul(257) as u16);
            self.external.c.memory.set(png_ptr.background().gray(), (self.external.c.memory.get(png_ptr.background().gray()) as i32).wrapping_mul(257) as u16);
        }
        self.external.c.memory.copy(png_ptr.background_1(), png_ptr.background());
        if self.external.c.memory.get(png_ptr.transformations()) & 8192 != 0 || self.external.c.memory.get(png_ptr.transformations()) & 6291456 != 0 && (self.png_gamma_significant(self.external.c.memory.get(png_ptr.colorspace().gamma())) != 0 || self.png_gamma_significant(self.external.c.memory.get(png_ptr.screen_gamma())) != 0) || self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 && (self.png_gamma_significant(self.external.c.memory.get(png_ptr.colorspace().gamma())) != 0 || self.png_gamma_significant(self.external.c.memory.get(png_ptr.screen_gamma())) != 0 || self.external.c.memory.get(png_ptr.background_gamma_type()) as i32 == 3 && self.png_gamma_significant(self.external.c.memory.get(png_ptr.background_gamma())) != 0) || self.external.c.memory.get(png_ptr.transformations()) & 8388608 != 0 && self.png_gamma_significant(self.external.c.memory.get(png_ptr.screen_gamma())) != 0 {
            self.png_build_gamma_table(png_ptr, self.external.c.memory.get(png_ptr.bit_depth()) as i32);
            if self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 {
                if self.external.c.memory.get(png_ptr.transformations()) & 6291456 != 0 {
                    self.png_warning(png_ptr, c!(b"libpng does not support gamma+background+rgb_to_gray"));
                }
                if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
                    let palette: Ptr<PngColorStruct> = self.external.c.memory.get(png_ptr.palette());
                    let num_palette: i32 = self.external.c.memory.get(png_ptr.num_palette()) as i32;
                    let mut i: i32 = 0;
                    if self.external.c.memory.get(png_ptr.background_gamma_type()) as i32 == 2 {
                        self.external.c.memory.set(back.red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(png_ptr.background().red()))));
                        self.external.c.memory.set(back.green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(png_ptr.background().green()))));
                        self.external.c.memory.set(back.blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(png_ptr.background().blue()))));
                        self.external.c.memory.set(back_1.red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(self.external.c.memory.get(png_ptr.background().red()))));
                        self.external.c.memory.set(back_1.green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(self.external.c.memory.get(png_ptr.background().green()))));
                        self.external.c.memory.set(back_1.blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(self.external.c.memory.get(png_ptr.background().blue()))));
                    } else {
                        let mut g: i32 = 0;
                        let mut gs: i32 = 0;
                        match self.external.c.memory.get(png_ptr.background_gamma_type()) as i32 {
                            1 => {
                                g = self.external.c.memory.get(png_ptr.screen_gamma());
                                gs = 100000;
                            }
                            2 => {
                                g = self.png_reciprocal(self.external.c.memory.get(png_ptr.colorspace().gamma()));
                                gs = self.png_reciprocal2(self.external.c.memory.get(png_ptr.colorspace().gamma()), self.external.c.memory.get(png_ptr.screen_gamma()));
                            }
                            3 => {
                                g = self.png_reciprocal(self.external.c.memory.get(png_ptr.background_gamma()));
                                gs = self.png_reciprocal2(self.external.c.memory.get(png_ptr.background_gamma()), self.external.c.memory.get(png_ptr.screen_gamma()));
                            }
                            _ => {
                                g = 100000;
                                gs = 100000;
                            }
                        }
                        if self.png_gamma_significant(gs) != 0 {
                            let value_3 = self.png_gamma_8bit_correct(self.external.c.memory.get(png_ptr.background().red()) as u32, gs);
                            self.external.c.memory.set(back.red(), value_3);
                            let value_4 = self.png_gamma_8bit_correct(self.external.c.memory.get(png_ptr.background().green()) as u32, gs);
                            self.external.c.memory.set(back.green(), value_4);
                            let value_5 = self.png_gamma_8bit_correct(self.external.c.memory.get(png_ptr.background().blue()) as u32, gs);
                            self.external.c.memory.set(back.blue(), value_5);
                        } else {
                            self.external.c.memory.set(back.red(), self.external.c.memory.get(png_ptr.background().red()) as u8);
                            self.external.c.memory.set(back.green(), self.external.c.memory.get(png_ptr.background().green()) as u8);
                            self.external.c.memory.set(back.blue(), self.external.c.memory.get(png_ptr.background().blue()) as u8);
                        }
                        if self.png_gamma_significant(g) != 0 {
                            let value_6 = self.png_gamma_8bit_correct(self.external.c.memory.get(png_ptr.background().red()) as u32, g);
                            self.external.c.memory.set(back_1.red(), value_6);
                            let value_7 = self.png_gamma_8bit_correct(self.external.c.memory.get(png_ptr.background().green()) as u32, g);
                            self.external.c.memory.set(back_1.green(), value_7);
                            let value_8 = self.png_gamma_8bit_correct(self.external.c.memory.get(png_ptr.background().blue()) as u32, g);
                            self.external.c.memory.set(back_1.blue(), value_8);
                        } else {
                            self.external.c.memory.set(back_1.red(), self.external.c.memory.get(png_ptr.background().red()) as u8);
                            self.external.c.memory.set(back_1.green(), self.external.c.memory.get(png_ptr.background().green()) as u8);
                            self.external.c.memory.set(back_1.blue(), self.external.c.memory.get(png_ptr.background().blue()) as u8);
                        }
                    }
                    i = 0;
                    while i < num_palette {
                        if i < self.external.c.memory.get(png_ptr.num_trans()) as i32 && self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32 != 255 {
                            if self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32 == 0 {
                                self.external.c.memory.copy(palette.at(i), back);
                            } else {
                                let mut v: u8 = 0;
                                let mut w: u8 = 0;
                                v = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(self.external.c.memory.get(palette.at(i).red())));
                                {
                                    let temp: u16 = (v as u16 as i32).wrapping_mul(self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32).wrapping_add((self.external.c.memory.get(back_1.red()) as u16 as i32).wrapping_mul((255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                    w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                }
                                self.external.c.memory.set(palette.at(i).red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_from_1()).at(w)));
                                v = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(self.external.c.memory.get(palette.at(i).green())));
                                {
                                    let temp: u16 = (v as u16 as i32).wrapping_mul(self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32).wrapping_add((self.external.c.memory.get(back_1.green()) as u16 as i32).wrapping_mul((255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                    w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                }
                                self.external.c.memory.set(palette.at(i).green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_from_1()).at(w)));
                                v = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(self.external.c.memory.get(palette.at(i).blue())));
                                {
                                    let temp: u16 = (v as u16 as i32).wrapping_mul(self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32).wrapping_add((self.external.c.memory.get(back_1.blue()) as u16 as i32).wrapping_mul((255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                    w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                }
                                self.external.c.memory.set(palette.at(i).blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_from_1()).at(w)));
                            }
                        } else {
                            self.external.c.memory.set(palette.at(i).red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(palette.at(i).red()))));
                            self.external.c.memory.set(palette.at(i).green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(palette.at(i).green()))));
                            self.external.c.memory.set(palette.at(i).blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(palette.at(i).blue()))));
                        }
                        i += 1;
                    }
                    self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294958975);
                } else {
                    let mut gs_sig: i32 = 0;
                    let mut g_sig: i32 = 0;
                    let mut g: i32 = 100000;
                    let mut gs: i32 = 100000;
                    match self.external.c.memory.get(png_ptr.background_gamma_type()) as i32 {
                        1 => {
                            g = self.external.c.memory.get(png_ptr.screen_gamma());
                        }
                        2 => {
                            g = self.png_reciprocal(self.external.c.memory.get(png_ptr.colorspace().gamma()));
                            gs = self.png_reciprocal2(self.external.c.memory.get(png_ptr.colorspace().gamma()), self.external.c.memory.get(png_ptr.screen_gamma()));
                        }
                        3 => {
                            g = self.png_reciprocal(self.external.c.memory.get(png_ptr.background_gamma()));
                            gs = self.png_reciprocal2(self.external.c.memory.get(png_ptr.background_gamma()), self.external.c.memory.get(png_ptr.screen_gamma()));
                        }
                        _ => {
                            self.png_error(png_ptr, c!(b"invalid background gamma type"));
                        }
                    }
                    g_sig = self.png_gamma_significant(g);
                    gs_sig = self.png_gamma_significant(gs);
                    if g_sig != 0 {
                        let value_9 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().gray()) as u32, g);
                        self.external.c.memory.set(png_ptr.background_1().gray(), value_9);
                    }
                    if gs_sig != 0 {
                        let value_10 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().gray()) as u32, gs);
                        self.external.c.memory.set(png_ptr.background().gray(), value_10);
                    }
                    if self.external.c.memory.get(png_ptr.background().red()) as i32 != self.external.c.memory.get(png_ptr.background().green()) as i32 || self.external.c.memory.get(png_ptr.background().red()) as i32 != self.external.c.memory.get(png_ptr.background().blue()) as i32 || self.external.c.memory.get(png_ptr.background().red()) as i32 != self.external.c.memory.get(png_ptr.background().gray()) as i32 {
                        if g_sig != 0 {
                            let value_11 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().red()) as u32, g);
                            self.external.c.memory.set(png_ptr.background_1().red(), value_11);
                            let value_12 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().green()) as u32, g);
                            self.external.c.memory.set(png_ptr.background_1().green(), value_12);
                            let value_13 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().blue()) as u32, g);
                            self.external.c.memory.set(png_ptr.background_1().blue(), value_13);
                        }
                        if gs_sig != 0 {
                            let value_14 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().red()) as u32, gs);
                            self.external.c.memory.set(png_ptr.background().red(), value_14);
                            let value_15 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().green()) as u32, gs);
                            self.external.c.memory.set(png_ptr.background().green(), value_15);
                            let value_16 = self.png_gamma_correct(png_ptr, self.external.c.memory.get(png_ptr.background().blue()) as u32, gs);
                            self.external.c.memory.set(png_ptr.background().blue(), value_16);
                        }
                    } else {
                        let value_17 = self.external.c.memory.get(png_ptr.background_1().gray());
                        self.external.c.memory.set(png_ptr.background_1().blue(), value_17);
                        let value_18 = value_17;
                        self.external.c.memory.set(png_ptr.background_1().green(), value_18);
                        self.external.c.memory.set(png_ptr.background_1().red(), value_18);
                        let value_19 = self.external.c.memory.get(png_ptr.background().gray());
                        self.external.c.memory.set(png_ptr.background().blue(), value_19);
                        let value_20 = value_19;
                        self.external.c.memory.set(png_ptr.background().green(), value_20);
                        self.external.c.memory.set(png_ptr.background().red(), value_20);
                    }
                    self.external.c.memory.set(png_ptr.background_gamma_type(), 1);
                }
            } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 && (self.external.c.memory.get(png_ptr.transformations()) & 4096 == 0 || self.external.c.memory.get(png_ptr.transformations()) & 6291456 == 0) {
                let palette: Ptr<PngColorStruct> = self.external.c.memory.get(png_ptr.palette());
                let num_palette: i32 = self.external.c.memory.get(png_ptr.num_palette()) as i32;
                let mut i: i32 = 0;
                i = 0;
                while i < num_palette {
                    self.external.c.memory.set(palette.at(i).red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(palette.at(i).red()))));
                    self.external.c.memory.set(palette.at(i).green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(palette.at(i).green()))));
                    self.external.c.memory.set(palette.at(i).blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(self.external.c.memory.get(palette.at(i).blue()))));
                    i += 1;
                }
                self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294959103);
            }
        } else if self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 && self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            let mut i: i32 = 0;
            let istop: i32 = self.external.c.memory.get(png_ptr.num_trans()) as i32;
            let palette: Ptr<PngColorStruct> = self.external.c.memory.get(png_ptr.palette());
            self.external.c.memory.set(back_2.red(), self.external.c.memory.get(png_ptr.background().red()) as u8);
            self.external.c.memory.set(back_2.green(), self.external.c.memory.get(png_ptr.background().green()) as u8);
            self.external.c.memory.set(back_2.blue(), self.external.c.memory.get(png_ptr.background().blue()) as u8);
            i = 0;
            while i < istop {
                if self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32 == 0 {
                    self.external.c.memory.copy(palette.at(i), back_2);
                } else if self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as i32 != 255 {
                    {
                        let temp: u16 = (self.external.c.memory.get(palette.at(i).red()) as u16 as i32).wrapping_mul(self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32).wrapping_add((self.external.c.memory.get(back_2.red()) as u16 as i32).wrapping_mul((255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                        self.external.c.memory.set(palette.at(i).red(), (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                    }
                    {
                        let temp: u16 = (self.external.c.memory.get(palette.at(i).green()) as u16 as i32).wrapping_mul(self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32).wrapping_add((self.external.c.memory.get(back_2.green()) as u16 as i32).wrapping_mul((255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                        self.external.c.memory.set(palette.at(i).green(), (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                    }
                    {
                        let temp: u16 = (self.external.c.memory.get(palette.at(i).blue()) as u16 as i32).wrapping_mul(self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32).wrapping_add((self.external.c.memory.get(back_2.blue()) as u16 as i32).wrapping_mul((255 - self.external.c.memory.get(self.external.c.memory.get(png_ptr.trans_alpha()).at(i)) as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                        self.external.c.memory.set(palette.at(i).blue(), (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                    }
                }
                i += 1;
            }
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294967167);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 8 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 4096 == 0 && self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            let mut i: i32 = 0;
            let istop: i32 = self.external.c.memory.get(png_ptr.num_palette()) as i32;
            let mut shift: i32 = 8 - self.external.c.memory.get(png_ptr.sig_bit().red()) as i32;
            self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294967287);
            if shift > 0 && shift < 8 {
                i = 0;
                while i < istop {
                    let mut component: i32 = self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(i).red()) as i32;
                    component >>= shift;
                    self.external.c.memory.set(self.external.c.memory.get(png_ptr.palette()).at(i).red(), component as u8);
                    i += 1;
                }
            }
            shift = 8 - self.external.c.memory.get(png_ptr.sig_bit().green()) as i32;
            if shift > 0 && shift < 8 {
                i = 0;
                while i < istop {
                    let mut component: i32 = self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(i).green()) as i32;
                    component >>= shift;
                    self.external.c.memory.set(self.external.c.memory.get(png_ptr.palette()).at(i).green(), component as u8);
                    i += 1;
                }
            }
            shift = 8 - self.external.c.memory.get(png_ptr.sig_bit().blue()) as i32;
            if shift > 0 && shift < 8 {
                i = 0;
                while i < istop {
                    let mut component: i32 = self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(i).blue()) as i32;
                    component >>= shift;
                    self.external.c.memory.set(self.external.c.memory.get(png_ptr.palette()).at(i).blue(), component as u8);
                    i += 1;
                }
            }
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_read_transform_info(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) {
        if self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 {
            if self.external.c.memory.get(info_ptr.color_type()) as i32 == 3 {
                if self.external.c.memory.get(png_ptr.num_trans()) as i32 > 0 {
                    self.external.c.memory.set(info_ptr.color_type(), 6);
                } else {
                    self.external.c.memory.set(info_ptr.color_type(), 2);
                }
                self.external.c.memory.set(info_ptr.bit_depth(), 8);
                self.external.c.memory.set(info_ptr.num_trans(), 0);
                if self.external.c.memory.get(png_ptr.palette()).is_null() {
                    self.png_error(png_ptr, c!(b"Palette is NULL in indexed image"));
                }
            } else {
                if self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 {
                    if self.external.c.memory.get(png_ptr.transformations()) & 33554432 != 0 {
                        self.external.c.memory.set(info_ptr.color_type(), (self.external.c.memory.get(info_ptr.color_type()) as i32 | 4) as u8);
                    }
                }
                if (self.external.c.memory.get(info_ptr.bit_depth()) as i32) < 8 {
                    self.external.c.memory.set(info_ptr.bit_depth(), 8);
                }
                self.external.c.memory.set(info_ptr.num_trans(), 0);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 {
            self.external.c.memory.copy(info_ptr.background(), png_ptr.background());
        }
        self.external.c.memory.set(info_ptr.colorspace().gamma(), self.external.c.memory.get(png_ptr.colorspace().gamma()));
        if self.external.c.memory.get(info_ptr.bit_depth()) as i32 == 16 {
            if self.external.c.memory.get(png_ptr.transformations()) & 67108864 != 0 {
                self.external.c.memory.set(info_ptr.bit_depth(), 8);
            }
            if self.external.c.memory.get(png_ptr.transformations()) & 1024 != 0 {
                self.external.c.memory.set(info_ptr.bit_depth(), 8);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 16384 != 0 {
            self.external.c.memory.set(info_ptr.color_type(), (self.external.c.memory.get(info_ptr.color_type()) as i32 | 2) as u8);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 6291456 != 0 {
            self.external.c.memory.set(info_ptr.color_type(), (self.external.c.memory.get(info_ptr.color_type()) as i32 & -3) as u8);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 64 != 0 {
            if (self.external.c.memory.get(info_ptr.color_type()) as i32 == 2 || self.external.c.memory.get(info_ptr.color_type()) as i32 == 6) && !self.external.c.memory.get(png_ptr.palette_lookup()).is_null() && self.external.c.memory.get(info_ptr.bit_depth()) as i32 == 8 {
                self.external.c.memory.set(info_ptr.color_type(), 3);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 512 != 0 && self.external.c.memory.get(info_ptr.bit_depth()) as i32 == 8 && self.external.c.memory.get(info_ptr.color_type()) as i32 != 3 {
            self.external.c.memory.set(info_ptr.bit_depth(), 16);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 4 != 0 && (self.external.c.memory.get(info_ptr.bit_depth()) as i32) < 8 {
            self.external.c.memory.set(info_ptr.bit_depth(), 8);
        }
        if self.external.c.memory.get(info_ptr.color_type()) as i32 == 3 {
            self.external.c.memory.set(info_ptr.channels(), 1);
        } else if self.external.c.memory.get(info_ptr.color_type()) as i32 & 2 != 0 {
            self.external.c.memory.set(info_ptr.channels(), 3);
        } else {
            self.external.c.memory.set(info_ptr.channels(), 1);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 262144 != 0 {
            self.external.c.memory.set(info_ptr.color_type(), (self.external.c.memory.get(info_ptr.color_type()) as i32 & -5) as u8);
            self.external.c.memory.set(info_ptr.num_trans(), 0);
        }
        if self.external.c.memory.get(info_ptr.color_type()) as i32 & 4 != 0 {
            self.external.c.memory.set(info_ptr.channels(), self.external.c.memory.get(info_ptr.channels()).wrapping_add(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 32768 != 0 && (self.external.c.memory.get(info_ptr.color_type()) as i32 == 2 || self.external.c.memory.get(info_ptr.color_type()) as i32 == 0) {
            self.external.c.memory.set(info_ptr.channels(), self.external.c.memory.get(info_ptr.channels()).wrapping_add(1));
            if self.external.c.memory.get(png_ptr.transformations()) & 16777216 != 0 {
                self.external.c.memory.set(info_ptr.color_type(), (self.external.c.memory.get(info_ptr.color_type()) as i32 | 4) as u8);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 1048576 != 0 {
            if self.external.c.memory.get(png_ptr.user_transform_depth()) as i32 != 0 {
                self.external.c.memory.set(info_ptr.bit_depth(), self.external.c.memory.get(png_ptr.user_transform_depth()));
            }
            if self.external.c.memory.get(png_ptr.user_transform_channels()) as i32 != 0 {
                self.external.c.memory.set(info_ptr.channels(), self.external.c.memory.get(png_ptr.user_transform_channels()));
            }
        }
        self.external.c.memory.set(info_ptr.pixel_depth(), (self.external.c.memory.get(info_ptr.channels()) as i32).wrapping_mul(self.external.c.memory.get(info_ptr.bit_depth()) as i32) as u8);
        self.external.c.memory.set(info_ptr.rowbytes(), if self.external.c.memory.get(info_ptr.pixel_depth()) as i32 >= 8 { (self.external.c.memory.get(info_ptr.width()) as u64).wrapping_mul(self.external.c.memory.get(info_ptr.pixel_depth()) as u64 >> 3) } else { (self.external.c.memory.get(info_ptr.width()) as u64).wrapping_mul(self.external.c.memory.get(info_ptr.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        self.external.c.memory.set(png_ptr.info_rowbytes(), self.external.c.memory.get(info_ptr.rowbytes()));
    }

    fn png_do_unpack(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if (self.external.c.memory.get(row_info.bit_depth()) as i32) < 8 {
            let mut i: u32 = 0;
            let row_width: u32 = self.external.c.memory.get(row_info.width());
            'select: {
                match self.external.c.memory.get(row_info.bit_depth()) as i32 {
                    1 => {
                        {
                            let mut sp: Ptr<u8> = row.at((row_width.wrapping_sub(1) >> 3) as u64);
                            let mut dp: Ptr<u8> = row.at(row_width as u64).at(-1);
                            let mut shift: u32 = 7_u32.wrapping_sub(row_width.wrapping_add(7) & 7);
                            i = 0;
                            while i < row_width {
                                self.external.c.memory.set(dp, (self.external.c.memory.get(sp) as i32 >> shift & 1) as u8);
                                if shift == 7 {
                                    shift = 0;
                                    sp = sp.at(-1);
                                } else {
                                    shift = shift.wrapping_add(1);
                                }
                                dp = dp.at(-1);
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                    2 => {
                        {
                            let mut sp: Ptr<u8> = row.at((row_width.wrapping_sub(1) >> 2) as u64);
                            let mut dp: Ptr<u8> = row.at(row_width as u64).at(-1);
                            let mut shift: u32 = 3_u32.wrapping_sub(row_width.wrapping_add(3) & 3) << 1;
                            i = 0;
                            while i < row_width {
                                self.external.c.memory.set(dp, (self.external.c.memory.get(sp) as i32 >> shift & 3) as u8);
                                if shift == 6 {
                                    shift = 0;
                                    sp = sp.at(-1);
                                } else {
                                    shift = shift.wrapping_add(2);
                                }
                                dp = dp.at(-1);
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                    4 => {
                        {
                            let mut sp: Ptr<u8> = row.at((row_width.wrapping_sub(1) >> 1) as u64);
                            let mut dp: Ptr<u8> = row.at(row_width as u64).at(-1);
                            let mut shift: u32 = 1_u32.wrapping_sub(row_width.wrapping_add(1) & 1) << 2;
                            i = 0;
                            while i < row_width {
                                self.external.c.memory.set(dp, (self.external.c.memory.get(sp) as i32 >> shift & 15) as u8);
                                if shift == 4 {
                                    shift = 0;
                                    sp = sp.at(-1);
                                } else {
                                    shift = 4;
                                }
                                dp = dp.at(-1);
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                    _ => {

                    }
                }
            }
            self.external.c.memory.set(row_info.bit_depth(), 8);
            self.external.c.memory.set(row_info.pixel_depth(), 8_i32.wrapping_mul(self.external.c.memory.get(row_info.channels()) as i32) as u8);
            self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(self.external.c.memory.get(row_info.channels()) as u32) as u64);
        }
    }

    fn png_do_unshift(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, sig_bits: Ptr<PngColor8Struct>) {
        let frame = self.external.c.memory.enter();
        let shift = self.external.c.memory.local::<i32>(4);
        let mut color_type: i32 = 0;
        color_type = self.external.c.memory.get(row_info.color_type()) as i32;
        if color_type != 3 {
            let mut channels: i32 = 0;
            let bit_depth: i32 = self.external.c.memory.get(row_info.bit_depth()) as i32;
            if color_type & 2 != 0 {
                let old = channels;
                channels += 1;
                self.external.c.memory.set(shift.at(old), bit_depth - self.external.c.memory.get(sig_bits.red()) as i32);
                let old_2 = channels;
                channels += 1;
                self.external.c.memory.set(shift.at(old_2), bit_depth - self.external.c.memory.get(sig_bits.green()) as i32);
                let old_3 = channels;
                channels += 1;
                self.external.c.memory.set(shift.at(old_3), bit_depth - self.external.c.memory.get(sig_bits.blue()) as i32);
            } else {
                let old_4 = channels;
                channels += 1;
                self.external.c.memory.set(shift.at(old_4), bit_depth - self.external.c.memory.get(sig_bits.gray()) as i32);
            }
            if color_type & 4 != 0 {
                let old_5 = channels;
                channels += 1;
                self.external.c.memory.set(shift.at(old_5), bit_depth - self.external.c.memory.get(sig_bits.alpha()) as i32);
            }
            {
                let mut c: i32 = 0;
                let mut have_shift: i32 = 0;
                have_shift = 0;
                c = have_shift;
                while c < channels {
                    if self.external.c.memory.get(shift.at(c)) <= 0 || self.external.c.memory.get(shift.at(c)) >= bit_depth {
                        self.external.c.memory.set(shift.at(c), 0);
                    } else {
                        have_shift = 1;
                    }
                    c += 1;
                }
                if have_shift == 0 {
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            'select: {
                match bit_depth {
                    2 => {
                        {
                            let mut bp: Ptr<u8> = row;
                            let bp_end: Ptr<u8> = bp.at(self.external.c.memory.get(row_info.rowbytes()));
                            while bp < bp_end {
                                let b: i32 = self.external.c.memory.get(bp) as i32 >> 1 & 85;
                                let old_6 = bp;
                                bp = old_6.at(1);
                                self.external.c.memory.set(old_6, b as u8);
                            }
                            break 'select;
                        }
                    }
                    4 => {
                        {
                            let mut bp: Ptr<u8> = row;
                            let bp_end: Ptr<u8> = bp.at(self.external.c.memory.get(row_info.rowbytes()));
                            let gray_shift: i32 = self.external.c.memory.get(shift);
                            let mut mask: i32 = 15_i32 >> gray_shift;
                            mask |= mask << 4;
                            while bp < bp_end {
                                let b: i32 = self.external.c.memory.get(bp) as i32 >> gray_shift & mask;
                                let old_7 = bp;
                                bp = old_7.at(1);
                                self.external.c.memory.set(old_7, b as u8);
                            }
                            break 'select;
                        }
                    }
                    8 => {
                        {
                            let mut bp: Ptr<u8> = row;
                            let bp_end: Ptr<u8> = bp.at(self.external.c.memory.get(row_info.rowbytes()));
                            let mut channel: i32 = 0;
                            while bp < bp_end {
                                let b: i32 = self.external.c.memory.get(bp) as i32 >> self.external.c.memory.get(shift.at(channel));
                                channel += 1;
                                if channel >= channels {
                                    channel = 0;
                                }
                                let old_8 = bp;
                                bp = old_8.at(1);
                                self.external.c.memory.set(old_8, b as u8);
                            }
                            break 'select;
                        }
                    }
                    16 => {
                        {
                            let mut bp: Ptr<u8> = row;
                            let bp_end: Ptr<u8> = bp.at(self.external.c.memory.get(row_info.rowbytes()));
                            let mut channel: i32 = 0;
                            while bp < bp_end {
                                let mut value: i32 = ((self.external.c.memory.get(bp) as i32) << 8) + self.external.c.memory.get(bp.at(1)) as i32;
                                value >>= self.external.c.memory.get(shift.at(channel));
                                channel += 1;
                                if channel >= channels {
                                    channel = 0;
                                }
                                let old_9 = bp;
                                bp = old_9.at(1);
                                self.external.c.memory.set(old_9, (value >> 8) as u8);
                                let old_10 = bp;
                                bp = old_10.at(1);
                                self.external.c.memory.set(old_10, value as u8);
                            }
                            break 'select;
                        }
                    }
                    _ => {

                    }
                }
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn png_do_scale_16_to_8(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
            let mut sp: Ptr<u8> = row;
            let mut dp: Ptr<u8> = row;
            let ep: Ptr<u8> = sp.at(self.external.c.memory.get(row_info.rowbytes()));
            while sp < ep {
                let old = sp;
                sp = old.at(1);
                let mut tmp: i32 = self.external.c.memory.get(old) as i32;
                let old_2 = sp;
                sp = old_2.at(1);
                tmp += (self.external.c.memory.get(old_2) as i32 - tmp + 128) * 65535 >> 24;
                let old_3 = dp;
                dp = old_3.at(1);
                self.external.c.memory.set(old_3, tmp as u8);
            }
            self.external.c.memory.set(row_info.bit_depth(), 8);
            self.external.c.memory.set(row_info.pixel_depth(), 8_i32.wrapping_mul(self.external.c.memory.get(row_info.channels()) as i32) as u8);
            self.external.c.memory.set(row_info.rowbytes(), self.external.c.memory.get(row_info.width()).wrapping_mul(self.external.c.memory.get(row_info.channels()) as u32) as u64);
        }
    }

    fn png_do_chop(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
            let mut sp: Ptr<u8> = row;
            let mut dp: Ptr<u8> = row;
            let ep: Ptr<u8> = sp.at(self.external.c.memory.get(row_info.rowbytes()));
            while sp < ep {
                let old = dp;
                dp = old.at(1);
                self.external.c.memory.set(old, self.external.c.memory.get(sp));
                sp = sp.at(2);
            }
            self.external.c.memory.set(row_info.bit_depth(), 8);
            self.external.c.memory.set(row_info.pixel_depth(), 8_i32.wrapping_mul(self.external.c.memory.get(row_info.channels()) as i32) as u8);
            self.external.c.memory.set(row_info.rowbytes(), self.external.c.memory.get(row_info.width()).wrapping_mul(self.external.c.memory.get(row_info.channels()) as u32) as u64);
        }
    }

    fn png_do_read_swap_alpha(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let save_2 = self.external.c.memory.local::<u8>(2);
        let save_3 = self.external.c.memory.local::<u8>(2);
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut save: u8 = 0;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    save = self.external.c.memory.get(sp);
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, save);
                    i = i.wrapping_add(1);
                }
            } else {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    self.external.c.memory.set(save_2, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    self.external.c.memory.set(save_2.at(1), self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(save_2));
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(save_2.at(1)));
                    i = i.wrapping_add(1);
                }
            }
        } else if self.external.c.memory.get(row_info.color_type()) as i32 == 4 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut save: u8 = 0;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    save = self.external.c.memory.get(sp);
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, save);
                    i = i.wrapping_add(1);
                }
            } else {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    self.external.c.memory.set(save_3, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    self.external.c.memory.set(save_3.at(1), self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(save_3));
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(save_3.at(1)));
                    i = i.wrapping_add(1);
                }
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn png_do_read_invert_alpha(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        let mut row_width: u32 = 0;
        row_width = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, (255 - self.external.c.memory.get(sp) as i32) as u8);
                    sp = sp.at(-3);
                    dp = sp;
                    i = i.wrapping_add(1);
                }
            } else {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, (255 - self.external.c.memory.get(sp) as i32) as u8);
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, (255 - self.external.c.memory.get(sp) as i32) as u8);
                    sp = sp.at(-6);
                    dp = sp;
                    i = i.wrapping_add(1);
                }
            }
        } else if self.external.c.memory.get(row_info.color_type()) as i32 == 4 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, (255 - self.external.c.memory.get(sp) as i32) as u8);
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                    i = i.wrapping_add(1);
                }
            } else {
                let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
                let mut dp: Ptr<u8> = sp;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, (255 - self.external.c.memory.get(sp) as i32) as u8);
                    sp = sp.at(-1);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, (255 - self.external.c.memory.get(sp) as i32) as u8);
                    sp = sp.at(-2);
                    dp = sp;
                    i = i.wrapping_add(1);
                }
            }
        }
    }

    fn png_do_read_filler(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, filler: u32, flags: u32) {
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        let hi_filler: u8 = (filler >> 8) as u8;
        let lo_filler: u8 = filler as u8;
        if self.external.c.memory.get(row_info.color_type()) as i32 == 0 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                if flags & 128 != 0 {
                    let mut sp: Ptr<u8> = row.at(row_width as u64);
                    let mut dp: Ptr<u8> = sp.at(row_width as u64);
                    i = 1;
                    while i < row_width {
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        i = i.wrapping_add(1);
                    }
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, lo_filler);
                    self.external.c.memory.set(row_info.channels(), 2);
                    self.external.c.memory.set(row_info.pixel_depth(), 16);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(2) as u64);
                } else {
                    let mut sp: Ptr<u8> = row.at(row_width as u64);
                    let mut dp: Ptr<u8> = sp.at(row_width as u64);
                    i = 0;
                    while i < row_width {
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(row_info.channels(), 2);
                    self.external.c.memory.set(row_info.pixel_depth(), 16);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(2) as u64);
                }
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                if flags & 128 != 0 {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(2));
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(2));
                    i = 1;
                    while i < row_width {
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, hi_filler);
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        i = i.wrapping_add(1);
                    }
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, lo_filler);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, hi_filler);
                    self.external.c.memory.set(row_info.channels(), 2);
                    self.external.c.memory.set(row_info.pixel_depth(), 32);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(4) as u64);
                } else {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(2));
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(2));
                    i = 0;
                    while i < row_width {
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, hi_filler);
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(row_info.channels(), 2);
                    self.external.c.memory.set(row_info.pixel_depth(), 32);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(4) as u64);
                }
            }
        } else if self.external.c.memory.get(row_info.color_type()) as i32 == 2 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                if flags & 128 != 0 {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(3));
                    let mut dp: Ptr<u8> = sp.at(row_width as u64);
                    i = 1;
                    while i < row_width {
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        i = i.wrapping_add(1);
                    }
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, lo_filler);
                    self.external.c.memory.set(row_info.channels(), 4);
                    self.external.c.memory.set(row_info.pixel_depth(), 32);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(4) as u64);
                } else {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(3));
                    let mut dp: Ptr<u8> = sp.at(row_width as u64);
                    i = 0;
                    while i < row_width {
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(row_info.channels(), 4);
                    self.external.c.memory.set(row_info.pixel_depth(), 32);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(4) as u64);
                }
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                if flags & 128 != 0 {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(6));
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(2));
                    i = 1;
                    while i < row_width {
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, hi_filler);
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        i = i.wrapping_add(1);
                    }
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, lo_filler);
                    dp = dp.at(-1);
                    self.external.c.memory.set(dp, hi_filler);
                    self.external.c.memory.set(row_info.channels(), 4);
                    self.external.c.memory.set(row_info.pixel_depth(), 64);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(8) as u64);
                } else {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(6));
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(2));
                    i = 0;
                    while i < row_width {
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        sp = sp.at(-1);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, lo_filler);
                        dp = dp.at(-1);
                        self.external.c.memory.set(dp, hi_filler);
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(row_info.channels(), 4);
                    self.external.c.memory.set(row_info.pixel_depth(), 64);
                    self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(8) as u64);
                }
            }
        }
    }

    fn png_do_gray_to_rgb(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.bit_depth()) as i32 >= 8 && self.external.c.memory.get(row_info.color_type()) as i32 & 2 == 0 {
            if self.external.c.memory.get(row_info.color_type()) as i32 == 0 {
                if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                    let mut sp: Ptr<u8> = row.at(row_width as u64).at(-1);
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(2));
                    i = 0;
                    while i < row_width {
                        let old = dp;
                        dp = old.at(-1);
                        self.external.c.memory.set(old, self.external.c.memory.get(sp));
                        let old_2 = dp;
                        dp = old_2.at(-1);
                        self.external.c.memory.set(old_2, self.external.c.memory.get(sp));
                        let old_3 = sp;
                        sp = old_3.at(-1);
                        let old_4 = dp;
                        dp = old_4.at(-1);
                        self.external.c.memory.set(old_4, self.external.c.memory.get(old_3));
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(2)).at(-1);
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(4));
                    i = 0;
                    while i < row_width {
                        let old_5 = dp;
                        dp = old_5.at(-1);
                        self.external.c.memory.set(old_5, self.external.c.memory.get(sp));
                        let old_6 = dp;
                        dp = old_6.at(-1);
                        self.external.c.memory.set(old_6, self.external.c.memory.get(sp.at(-1)));
                        let old_7 = dp;
                        dp = old_7.at(-1);
                        self.external.c.memory.set(old_7, self.external.c.memory.get(sp));
                        let old_8 = dp;
                        dp = old_8.at(-1);
                        self.external.c.memory.set(old_8, self.external.c.memory.get(sp.at(-1)));
                        let old_9 = sp;
                        sp = old_9.at(-1);
                        let old_10 = dp;
                        dp = old_10.at(-1);
                        self.external.c.memory.set(old_10, self.external.c.memory.get(old_9));
                        let old_11 = sp;
                        sp = old_11.at(-1);
                        let old_12 = dp;
                        dp = old_12.at(-1);
                        self.external.c.memory.set(old_12, self.external.c.memory.get(old_11));
                        i = i.wrapping_add(1);
                    }
                }
            } else if self.external.c.memory.get(row_info.color_type()) as i32 == 4 {
                if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(2)).at(-1);
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(2));
                    i = 0;
                    while i < row_width {
                        let old_13 = sp;
                        sp = old_13.at(-1);
                        let old_14 = dp;
                        dp = old_14.at(-1);
                        self.external.c.memory.set(old_14, self.external.c.memory.get(old_13));
                        let old_15 = dp;
                        dp = old_15.at(-1);
                        self.external.c.memory.set(old_15, self.external.c.memory.get(sp));
                        let old_16 = dp;
                        dp = old_16.at(-1);
                        self.external.c.memory.set(old_16, self.external.c.memory.get(sp));
                        let old_17 = sp;
                        sp = old_17.at(-1);
                        let old_18 = dp;
                        dp = old_18.at(-1);
                        self.external.c.memory.set(old_18, self.external.c.memory.get(old_17));
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut sp: Ptr<u8> = row.at((row_width as u64).wrapping_mul(4)).at(-1);
                    let mut dp: Ptr<u8> = sp.at((row_width as u64).wrapping_mul(4));
                    i = 0;
                    while i < row_width {
                        let old_19 = sp;
                        sp = old_19.at(-1);
                        let old_20 = dp;
                        dp = old_20.at(-1);
                        self.external.c.memory.set(old_20, self.external.c.memory.get(old_19));
                        let old_21 = sp;
                        sp = old_21.at(-1);
                        let old_22 = dp;
                        dp = old_22.at(-1);
                        self.external.c.memory.set(old_22, self.external.c.memory.get(old_21));
                        let old_23 = dp;
                        dp = old_23.at(-1);
                        self.external.c.memory.set(old_23, self.external.c.memory.get(sp));
                        let old_24 = dp;
                        dp = old_24.at(-1);
                        self.external.c.memory.set(old_24, self.external.c.memory.get(sp.at(-1)));
                        let old_25 = dp;
                        dp = old_25.at(-1);
                        self.external.c.memory.set(old_25, self.external.c.memory.get(sp));
                        let old_26 = dp;
                        dp = old_26.at(-1);
                        self.external.c.memory.set(old_26, self.external.c.memory.get(sp.at(-1)));
                        let old_27 = sp;
                        sp = old_27.at(-1);
                        let old_28 = dp;
                        dp = old_28.at(-1);
                        self.external.c.memory.set(old_28, self.external.c.memory.get(old_27));
                        let old_29 = sp;
                        sp = old_29.at(-1);
                        let old_30 = dp;
                        dp = old_30.at(-1);
                        self.external.c.memory.set(old_30, self.external.c.memory.get(old_29));
                        i = i.wrapping_add(1);
                    }
                }
            }
            self.external.c.memory.set(row_info.channels(), (self.external.c.memory.get(row_info.channels()) as i32 + 2) as u8);
            self.external.c.memory.set(row_info.color_type(), (self.external.c.memory.get(row_info.color_type()) as i32 | 2) as u8);
            self.external.c.memory.set(row_info.pixel_depth(), (self.external.c.memory.get(row_info.channels()) as i32).wrapping_mul(self.external.c.memory.get(row_info.bit_depth()) as i32) as u8);
            self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        }
    }

    pub(crate) fn png_do_rgb_to_gray(&mut self, png_ptr: Ptr<PngStructDef>, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) -> i32 {
        let mut rgb_error: i32 = 0;
        if self.external.c.memory.get(row_info.color_type()) as i32 & 1 == 0 && self.external.c.memory.get(row_info.color_type()) as i32 & 2 != 0 {
            let rc: u32 = self.external.c.memory.get(png_ptr.rgb_to_gray_red_coeff()) as u32;
            let gc: u32 = self.external.c.memory.get(png_ptr.rgb_to_gray_green_coeff()) as u32;
            let bc: u32 = 32768_u32.wrapping_sub(rc).wrapping_sub(gc);
            let row_width: u32 = self.external.c.memory.get(row_info.width());
            let have_alpha: i32 = i32::from(self.external.c.memory.get(row_info.color_type()) as i32 & 4 != 0);
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                if !self.external.c.memory.get(png_ptr.gamma_from_1()).is_null() && !self.external.c.memory.get(png_ptr.gamma_to_1()).is_null() {
                    let mut sp: Ptr<u8> = row;
                    let mut dp: Ptr<u8> = row;
                    let mut i: u32 = 0;
                    i = 0;
                    while i < row_width {
                        let old = sp;
                        sp = old.at(1);
                        let mut red: u8 = self.external.c.memory.get(old);
                        let old_2 = sp;
                        sp = old_2.at(1);
                        let mut green: u8 = self.external.c.memory.get(old_2);
                        let old_3 = sp;
                        sp = old_3.at(1);
                        let mut blue: u8 = self.external.c.memory.get(old_3);
                        if red as i32 != green as i32 || red as i32 != blue as i32 {
                            red = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(red));
                            green = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(green));
                            blue = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_to_1()).at(blue));
                            rgb_error |= 1;
                            let old_4 = dp;
                            dp = old_4.at(1);
                            self.external.c.memory.set(old_4, self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_from_1()).at(rc.wrapping_mul(red as u32).wrapping_add(gc.wrapping_mul(green as u32)).wrapping_add(bc.wrapping_mul(blue as u32)).wrapping_add(16384) >> 15)));
                        } else {
                            if !self.external.c.memory.get(png_ptr.gamma_table()).is_null() {
                                red = self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_table()).at(red));
                            }
                            let old_5 = dp;
                            dp = old_5.at(1);
                            self.external.c.memory.set(old_5, red);
                        }
                        if have_alpha != 0 {
                            let old_6 = sp;
                            sp = old_6.at(1);
                            let old_7 = dp;
                            dp = old_7.at(1);
                            self.external.c.memory.set(old_7, self.external.c.memory.get(old_6));
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut sp: Ptr<u8> = row;
                    let mut dp: Ptr<u8> = row;
                    let mut i: u32 = 0;
                    i = 0;
                    while i < row_width {
                        let old_8 = sp;
                        sp = old_8.at(1);
                        let red: u8 = self.external.c.memory.get(old_8);
                        let old_9 = sp;
                        sp = old_9.at(1);
                        let green: u8 = self.external.c.memory.get(old_9);
                        let old_10 = sp;
                        sp = old_10.at(1);
                        let blue: u8 = self.external.c.memory.get(old_10);
                        if red as i32 != green as i32 || red as i32 != blue as i32 {
                            rgb_error |= 1;
                            let old_11 = dp;
                            dp = old_11.at(1);
                            self.external.c.memory.set(old_11, (rc.wrapping_mul(red as u32).wrapping_add(gc.wrapping_mul(green as u32)).wrapping_add(bc.wrapping_mul(blue as u32)) >> 15) as u8);
                        } else {
                            let old_12 = dp;
                            dp = old_12.at(1);
                            self.external.c.memory.set(old_12, red);
                        }
                        if have_alpha != 0 {
                            let old_13 = sp;
                            sp = old_13.at(1);
                            let old_14 = dp;
                            dp = old_14.at(1);
                            self.external.c.memory.set(old_14, self.external.c.memory.get(old_13));
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else if !self.external.c.memory.get(png_ptr.gamma_16_to_1()).is_null() && !self.external.c.memory.get(png_ptr.gamma_16_from_1()).is_null() {
                let mut sp: Ptr<u8> = row;
                let mut dp: Ptr<u8> = row;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    let mut red: u16 = 0;
                    let mut green: u16 = 0;
                    let mut blue: u16 = 0;
                    let mut w: u16 = 0;
                    let mut hi: u8 = 0;
                    let mut lo: u8 = 0;
                    let old_15 = sp;
                    sp = old_15.at(1);
                    hi = self.external.c.memory.get(old_15);
                    let old_16 = sp;
                    sp = old_16.at(1);
                    lo = self.external.c.memory.get(old_16);
                    red = ((hi as i32) << 8 | lo as i32) as u16;
                    let old_17 = sp;
                    sp = old_17.at(1);
                    hi = self.external.c.memory.get(old_17);
                    let old_18 = sp;
                    sp = old_18.at(1);
                    lo = self.external.c.memory.get(old_18);
                    green = ((hi as i32) << 8 | lo as i32) as u16;
                    let old_19 = sp;
                    sp = old_19.at(1);
                    hi = self.external.c.memory.get(old_19);
                    let old_20 = sp;
                    sp = old_20.at(1);
                    lo = self.external.c.memory.get(old_20);
                    blue = ((hi as i32) << 8 | lo as i32) as u16;
                    if red as i32 == green as i32 && red as i32 == blue as i32 {
                        if !self.external.c.memory.get(png_ptr.gamma_16_table()).is_null() {
                            w = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_table()).at((red as i32 & 255) >> self.external.c.memory.get(png_ptr.gamma_shift()))).at(red as i32 >> 8));
                        } else {
                            w = red;
                        }
                    } else {
                        let red_1: u16 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_to_1()).at((red as i32 & 255) >> self.external.c.memory.get(png_ptr.gamma_shift()))).at(red as i32 >> 8));
                        let green_1: u16 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_to_1()).at((green as i32 & 255) >> self.external.c.memory.get(png_ptr.gamma_shift()))).at(green as i32 >> 8));
                        let blue_1: u16 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_to_1()).at((blue as i32 & 255) >> self.external.c.memory.get(png_ptr.gamma_shift()))).at(blue as i32 >> 8));
                        let gray16: u16 = (rc.wrapping_mul(red_1 as u32).wrapping_add(gc.wrapping_mul(green_1 as u32)).wrapping_add(bc.wrapping_mul(blue_1 as u32)).wrapping_add(16384) >> 15) as u16;
                        w = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_from_1()).at((gray16 as i32 & 255) >> self.external.c.memory.get(png_ptr.gamma_shift()))).at(gray16 as i32 >> 8));
                        rgb_error |= 1;
                    }
                    let old_21 = dp;
                    dp = old_21.at(1);
                    self.external.c.memory.set(old_21, (w as i32 >> 8 & 255) as u8);
                    let old_22 = dp;
                    dp = old_22.at(1);
                    self.external.c.memory.set(old_22, (w as i32 & 255) as u8);
                    if have_alpha != 0 {
                        let old_23 = sp;
                        sp = old_23.at(1);
                        let old_24 = dp;
                        dp = old_24.at(1);
                        self.external.c.memory.set(old_24, self.external.c.memory.get(old_23));
                        let old_25 = sp;
                        sp = old_25.at(1);
                        let old_26 = dp;
                        dp = old_26.at(1);
                        self.external.c.memory.set(old_26, self.external.c.memory.get(old_25));
                    }
                    i = i.wrapping_add(1);
                }
            } else {
                let mut sp: Ptr<u8> = row;
                let mut dp: Ptr<u8> = row;
                let mut i: u32 = 0;
                i = 0;
                while i < row_width {
                    let mut red: u16 = 0;
                    let mut green: u16 = 0;
                    let mut blue: u16 = 0;
                    let mut gray16: u16 = 0;
                    let mut hi: u8 = 0;
                    let mut lo: u8 = 0;
                    let old_27 = sp;
                    sp = old_27.at(1);
                    hi = self.external.c.memory.get(old_27);
                    let old_28 = sp;
                    sp = old_28.at(1);
                    lo = self.external.c.memory.get(old_28);
                    red = ((hi as i32) << 8 | lo as i32) as u16;
                    let old_29 = sp;
                    sp = old_29.at(1);
                    hi = self.external.c.memory.get(old_29);
                    let old_30 = sp;
                    sp = old_30.at(1);
                    lo = self.external.c.memory.get(old_30);
                    green = ((hi as i32) << 8 | lo as i32) as u16;
                    let old_31 = sp;
                    sp = old_31.at(1);
                    hi = self.external.c.memory.get(old_31);
                    let old_32 = sp;
                    sp = old_32.at(1);
                    lo = self.external.c.memory.get(old_32);
                    blue = ((hi as i32) << 8 | lo as i32) as u16;
                    if red as i32 != green as i32 || red as i32 != blue as i32 {
                        rgb_error |= 1;
                    }
                    gray16 = (rc.wrapping_mul(red as u32).wrapping_add(gc.wrapping_mul(green as u32)).wrapping_add(bc.wrapping_mul(blue as u32)).wrapping_add(16384) >> 15) as u16;
                    let old_33 = dp;
                    dp = old_33.at(1);
                    self.external.c.memory.set(old_33, (gray16 as i32 >> 8 & 255) as u8);
                    let old_34 = dp;
                    dp = old_34.at(1);
                    self.external.c.memory.set(old_34, (gray16 as i32 & 255) as u8);
                    if have_alpha != 0 {
                        let old_35 = sp;
                        sp = old_35.at(1);
                        let old_36 = dp;
                        dp = old_36.at(1);
                        self.external.c.memory.set(old_36, self.external.c.memory.get(old_35));
                        let old_37 = sp;
                        sp = old_37.at(1);
                        let old_38 = dp;
                        dp = old_38.at(1);
                        self.external.c.memory.set(old_38, self.external.c.memory.get(old_37));
                    }
                    i = i.wrapping_add(1);
                }
            }
            self.external.c.memory.set(row_info.channels(), (self.external.c.memory.get(row_info.channels()) as i32 - 2) as u8);
            self.external.c.memory.set(row_info.color_type(), (self.external.c.memory.get(row_info.color_type()) as i32 & -3) as u8);
            self.external.c.memory.set(row_info.pixel_depth(), (self.external.c.memory.get(row_info.channels()) as i32).wrapping_mul(self.external.c.memory.get(row_info.bit_depth()) as i32) as u8);
            self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        }
        rgb_error
    }

    fn png_do_compose(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, png_ptr: Ptr<PngStructDef>) {
        let gamma_table: Ptr<u8> = self.external.c.memory.get(png_ptr.gamma_table());
        let gamma_from_1: Ptr<u8> = self.external.c.memory.get(png_ptr.gamma_from_1());
        let gamma_to_1: Ptr<u8> = self.external.c.memory.get(png_ptr.gamma_to_1());
        let gamma_16: Ptr<Ptr<u16>> = self.external.c.memory.get(png_ptr.gamma_16_table());
        let gamma_16_from_1: Ptr<Ptr<u16>> = self.external.c.memory.get(png_ptr.gamma_16_from_1());
        let gamma_16_to_1: Ptr<Ptr<u16>> = self.external.c.memory.get(png_ptr.gamma_16_to_1());
        let gamma_shift: i32 = self.external.c.memory.get(png_ptr.gamma_shift());
        let optimize: i32 = i32::from(self.external.c.memory.get(png_ptr.flags()) & 8192 != 0);
        let mut sp: Ptr<u8> = Ptr::null();
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        let mut shift: i32 = 0;
        'select_2: {
            match self.external.c.memory.get(row_info.color_type()) as i32 {
                0 => {
                    {
                        'select: {
                            match self.external.c.memory.get(row_info.bit_depth()) as i32 {
                                1 => {
                                    {
                                        sp = row;
                                        shift = 7;
                                        i = 0;
                                        while i < row_width {
                                            if (self.external.c.memory.get(sp) as i32 >> shift & 1) as u16 as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 32639_i32 >> 7 - shift) as u32;
                                                tmp |= ((self.external.c.memory.get(png_ptr.background().gray()) as i32) << shift) as u32;
                                                self.external.c.memory.set(sp, (tmp & 255) as u8);
                                            }
                                            if shift == 0 {
                                                shift = 7;
                                                sp = sp.at(1);
                                            } else {
                                                shift -= 1;
                                            }
                                            i = i.wrapping_add(1);
                                        }
                                        break 'select;
                                    }
                                }
                                2 => {
                                    {
                                        if !gamma_table.is_null() {
                                            sp = row;
                                            shift = 6;
                                            i = 0;
                                            while i < row_width {
                                                if (self.external.c.memory.get(sp) as i32 >> shift & 3) as u16 as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 16191_i32 >> 6 - shift) as u32;
                                                    tmp |= (self.external.c.memory.get(png_ptr.background().gray()) as u32) << shift;
                                                    self.external.c.memory.set(sp, (tmp & 255) as u8);
                                                } else {
                                                    let p: u32 = (self.external.c.memory.get(sp) as i32 >> shift & 3) as u32;
                                                    let g: u32 = (self.external.c.memory.get(gamma_table.at(p | p << 2 | p << 4 | p << 6)) as i32 >> 6 & 3) as u32;
                                                    let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 16191_i32 >> 6 - shift) as u32;
                                                    tmp |= g << shift;
                                                    self.external.c.memory.set(sp, (tmp & 255) as u8);
                                                }
                                                if shift == 0 {
                                                    shift = 6;
                                                    sp = sp.at(1);
                                                } else {
                                                    shift -= 2;
                                                }
                                                i = i.wrapping_add(1);
                                            }
                                        } else {
                                            sp = row;
                                            shift = 6;
                                            i = 0;
                                            while i < row_width {
                                                if (self.external.c.memory.get(sp) as i32 >> shift & 3) as u16 as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 16191_i32 >> 6 - shift) as u32;
                                                    tmp |= (self.external.c.memory.get(png_ptr.background().gray()) as u32) << shift;
                                                    self.external.c.memory.set(sp, (tmp & 255) as u8);
                                                }
                                                if shift == 0 {
                                                    shift = 6;
                                                    sp = sp.at(1);
                                                } else {
                                                    shift -= 2;
                                                }
                                                i = i.wrapping_add(1);
                                            }
                                        }
                                        break 'select;
                                    }
                                }
                                4 => {
                                    {
                                        if !gamma_table.is_null() {
                                            sp = row;
                                            shift = 4;
                                            i = 0;
                                            while i < row_width {
                                                if (self.external.c.memory.get(sp) as i32 >> shift & 15) as u16 as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 3855_i32 >> 4 - shift) as u32;
                                                    tmp |= ((self.external.c.memory.get(png_ptr.background().gray()) as i32) << shift) as u32;
                                                    self.external.c.memory.set(sp, (tmp & 255) as u8);
                                                } else {
                                                    let p: u32 = (self.external.c.memory.get(sp) as i32 >> shift & 15) as u32;
                                                    let g: u32 = (self.external.c.memory.get(gamma_table.at(p | p << 4)) as i32 >> 4 & 15) as u32;
                                                    let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 3855_i32 >> 4 - shift) as u32;
                                                    tmp |= g << shift;
                                                    self.external.c.memory.set(sp, (tmp & 255) as u8);
                                                }
                                                if shift == 0 {
                                                    shift = 4;
                                                    sp = sp.at(1);
                                                } else {
                                                    shift -= 4;
                                                }
                                                i = i.wrapping_add(1);
                                            }
                                        } else {
                                            sp = row;
                                            shift = 4;
                                            i = 0;
                                            while i < row_width {
                                                if (self.external.c.memory.get(sp) as i32 >> shift & 15) as u16 as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    let mut tmp: u32 = (self.external.c.memory.get(sp) as i32 & 3855_i32 >> 4 - shift) as u32;
                                                    tmp |= ((self.external.c.memory.get(png_ptr.background().gray()) as i32) << shift) as u32;
                                                    self.external.c.memory.set(sp, (tmp & 255) as u8);
                                                }
                                                if shift == 0 {
                                                    shift = 4;
                                                    sp = sp.at(1);
                                                } else {
                                                    shift -= 4;
                                                }
                                                i = i.wrapping_add(1);
                                            }
                                        }
                                        break 'select;
                                    }
                                }
                                8 => {
                                    {
                                        if !gamma_table.is_null() {
                                            sp = row;
                                            i = 0;
                                            while i < row_width {
                                                if self.external.c.memory.get(sp) as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().gray()) as u8);
                                                } else {
                                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                                }
                                                i = i.wrapping_add(1);
                                                sp = sp.at(1);
                                            }
                                        } else {
                                            sp = row;
                                            i = 0;
                                            while i < row_width {
                                                if self.external.c.memory.get(sp) as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().gray()) as u8);
                                                }
                                                i = i.wrapping_add(1);
                                                sp = sp.at(1);
                                            }
                                        }
                                        break 'select;
                                    }
                                }
                                16 => {
                                    {
                                        if !gamma_16.is_null() {
                                            sp = row;
                                            i = 0;
                                            while i < row_width {
                                                let mut v: u16 = 0;
                                                v = (((self.external.c.memory.get(sp) as i32) << 8) + self.external.c.memory.get(sp.at(1)) as i32) as u16;
                                                if v as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().gray()) as i32 >> 8 & 255) as u8);
                                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().gray()) as i32 & 255) as u8);
                                                } else {
                                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                                }
                                                i = i.wrapping_add(1);
                                                sp = sp.at(2);
                                            }
                                        } else {
                                            sp = row;
                                            i = 0;
                                            while i < row_width {
                                                let mut v: u16 = 0;
                                                v = (((self.external.c.memory.get(sp) as i32) << 8) + self.external.c.memory.get(sp.at(1)) as i32) as u16;
                                                if v as i32 == self.external.c.memory.get(png_ptr.trans_color().gray()) as i32 {
                                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().gray()) as i32 >> 8 & 255) as u8);
                                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().gray()) as i32 & 255) as u8);
                                                }
                                                i = i.wrapping_add(1);
                                                sp = sp.at(2);
                                            }
                                        }
                                        break 'select;
                                    }
                                }
                                _ => {

                                }
                            }
                        }
                        break 'select_2;
                    }
                }
                2 => {
                    {
                        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                            if !gamma_table.is_null() {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    if self.external.c.memory.get(sp) as i32 == self.external.c.memory.get(png_ptr.trans_color().red()) as i32 && self.external.c.memory.get(sp.at(1)) as i32 == self.external.c.memory.get(png_ptr.trans_color().green()) as i32 && self.external.c.memory.get(sp.at(2)) as i32 == self.external.c.memory.get(png_ptr.trans_color().blue()) as i32 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().red()) as u8);
                                        self.external.c.memory.set(sp.at(1), self.external.c.memory.get(png_ptr.background().green()) as u8);
                                        self.external.c.memory.set(sp.at(2), self.external.c.memory.get(png_ptr.background().blue()) as u8);
                                    } else {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                        self.external.c.memory.set(sp.at(1), self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp.at(1)))));
                                        self.external.c.memory.set(sp.at(2), self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp.at(2)))));
                                    }
                                    i = i.wrapping_add(1);
                                    sp = sp.at(3);
                                }
                            } else {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    if self.external.c.memory.get(sp) as i32 == self.external.c.memory.get(png_ptr.trans_color().red()) as i32 && self.external.c.memory.get(sp.at(1)) as i32 == self.external.c.memory.get(png_ptr.trans_color().green()) as i32 && self.external.c.memory.get(sp.at(2)) as i32 == self.external.c.memory.get(png_ptr.trans_color().blue()) as i32 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().red()) as u8);
                                        self.external.c.memory.set(sp.at(1), self.external.c.memory.get(png_ptr.background().green()) as u8);
                                        self.external.c.memory.set(sp.at(2), self.external.c.memory.get(png_ptr.background().blue()) as u8);
                                    }
                                    i = i.wrapping_add(1);
                                    sp = sp.at(3);
                                }
                            }
                        } else if !gamma_16.is_null() {
                            sp = row;
                            i = 0;
                            while i < row_width {
                                let r: u16 = (((self.external.c.memory.get(sp) as i32) << 8) + self.external.c.memory.get(sp.at(1)) as i32) as u16;
                                let g: u16 = (((self.external.c.memory.get(sp.at(2)) as i32) << 8) + self.external.c.memory.get(sp.at(3)) as i32) as u16;
                                let b: u16 = (((self.external.c.memory.get(sp.at(4)) as i32) << 8) + self.external.c.memory.get(sp.at(5)) as i32) as u16;
                                if r as i32 == self.external.c.memory.get(png_ptr.trans_color().red()) as i32 && g as i32 == self.external.c.memory.get(png_ptr.trans_color().green()) as i32 && b as i32 == self.external.c.memory.get(png_ptr.trans_color().blue()) as i32 {
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().red()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().red()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(2), (self.external.c.memory.get(png_ptr.background().green()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (self.external.c.memory.get(png_ptr.background().green()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(4), (self.external.c.memory.get(png_ptr.background().blue()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (self.external.c.memory.get(png_ptr.background().blue()) as i32 & 255) as u8);
                                } else {
                                    let mut v: u16 = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(3)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp.at(2))));
                                    self.external.c.memory.set(sp.at(2), (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (v as i32 & 255) as u8);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(5)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp.at(4))));
                                    self.external.c.memory.set(sp.at(4), (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (v as i32 & 255) as u8);
                                }
                                i = i.wrapping_add(1);
                                sp = sp.at(6);
                            }
                        } else {
                            sp = row;
                            i = 0;
                            while i < row_width {
                                let r: u16 = (((self.external.c.memory.get(sp) as i32) << 8) + self.external.c.memory.get(sp.at(1)) as i32) as u16;
                                let g: u16 = (((self.external.c.memory.get(sp.at(2)) as i32) << 8) + self.external.c.memory.get(sp.at(3)) as i32) as u16;
                                let b: u16 = (((self.external.c.memory.get(sp.at(4)) as i32) << 8) + self.external.c.memory.get(sp.at(5)) as i32) as u16;
                                if r as i32 == self.external.c.memory.get(png_ptr.trans_color().red()) as i32 && g as i32 == self.external.c.memory.get(png_ptr.trans_color().green()) as i32 && b as i32 == self.external.c.memory.get(png_ptr.trans_color().blue()) as i32 {
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().red()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().red()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(2), (self.external.c.memory.get(png_ptr.background().green()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (self.external.c.memory.get(png_ptr.background().green()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(4), (self.external.c.memory.get(png_ptr.background().blue()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (self.external.c.memory.get(png_ptr.background().blue()) as i32 & 255) as u8);
                                }
                                i = i.wrapping_add(1);
                                sp = sp.at(6);
                            }
                        }
                        break 'select_2;
                    }
                }
                4 => {
                    {
                        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                            if !gamma_to_1.is_null() && !gamma_from_1.is_null() && !gamma_table.is_null() {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let a: u16 = self.external.c.memory.get(sp.at(1)) as u16;
                                    if a as i32 == 255 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    } else if a as i32 == 0 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().gray()) as u8);
                                    } else {
                                        let mut v: u8 = 0;
                                        let mut w: u8 = 0;
                                        v = self.external.c.memory.get(gamma_to_1.at(self.external.c.memory.get(sp)));
                                        {
                                            let temp: u16 = (v as u16 as i32).wrapping_mul(a as i32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().gray()) as i32).wrapping_mul((255 - a as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                        }
                                        if optimize == 0 {
                                            w = self.external.c.memory.get(gamma_from_1.at(w));
                                        }
                                        self.external.c.memory.set(sp, w);
                                    }
                                    i = i.wrapping_add(1);
                                    sp = sp.at(2);
                                }
                            } else {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let a: u8 = self.external.c.memory.get(sp.at(1));
                                    if a as i32 == 0 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().gray()) as u8);
                                    } else if (a as i32) < 255 {
                                        let temp: u16 = (self.external.c.memory.get(sp) as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background().gray()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                        self.external.c.memory.set(sp, (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                                    }
                                    i = i.wrapping_add(1);
                                    sp = sp.at(2);
                                }
                            }
                        } else if !gamma_16.is_null() && !gamma_16_from_1.is_null() && !gamma_16_to_1.is_null() {
                            sp = row;
                            i = 0;
                            while i < row_width {
                                let a: u16 = (((self.external.c.memory.get(sp.at(2)) as i32) << 8) + self.external.c.memory.get(sp.at(3)) as i32) as u16;
                                if a as i32 == 65535 {
                                    let mut v: u16 = 0;
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                } else if a as i32 == 0 {
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().gray()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().gray()) as i32 & 255) as u8);
                                } else {
                                    let mut g: u16 = 0;
                                    let mut v: u16 = 0;
                                    let mut w: u16 = 0;
                                    g = self.external.c.memory.get(self.external.c.memory.get(gamma_16_to_1.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    {
                                        let temp: u32 = (g as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().gray()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        v = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    if optimize != 0 {
                                        w = v;
                                    } else {
                                        w = self.external.c.memory.get(self.external.c.memory.get(gamma_16_from_1.at((v as i32 & 255) >> gamma_shift)).at(v as i32 >> 8));
                                    }
                                    self.external.c.memory.set(sp, (w as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (w as i32 & 255) as u8);
                                }
                                i = i.wrapping_add(1);
                                sp = sp.at(4);
                            }
                        } else {
                            sp = row;
                            i = 0;
                            while i < row_width {
                                let a: u16 = (((self.external.c.memory.get(sp.at(2)) as i32) << 8) + self.external.c.memory.get(sp.at(3)) as i32) as u16;
                                if a as i32 == 0 {
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().gray()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().gray()) as i32 & 255) as u8);
                                } else if (a as i32) < 65535 {
                                    let mut g: u16 = 0;
                                    let mut v: u16 = 0;
                                    g = (((self.external.c.memory.get(sp) as i32) << 8) + self.external.c.memory.get(sp.at(1)) as i32) as u16;
                                    {
                                        let temp: u32 = (g as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background().gray()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        v = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                }
                                i = i.wrapping_add(1);
                                sp = sp.at(4);
                            }
                        }
                        break 'select_2;
                    }
                }
                6 => {
                    {
                        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                            if !gamma_to_1.is_null() && !gamma_from_1.is_null() && !gamma_table.is_null() {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let a: u8 = self.external.c.memory.get(sp.at(3));
                                    if a as i32 == 255 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                        self.external.c.memory.set(sp.at(1), self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp.at(1)))));
                                        self.external.c.memory.set(sp.at(2), self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp.at(2)))));
                                    } else if a as i32 == 0 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().red()) as u8);
                                        self.external.c.memory.set(sp.at(1), self.external.c.memory.get(png_ptr.background().green()) as u8);
                                        self.external.c.memory.set(sp.at(2), self.external.c.memory.get(png_ptr.background().blue()) as u8);
                                    } else {
                                        let mut v: u8 = 0;
                                        let mut w: u8 = 0;
                                        v = self.external.c.memory.get(gamma_to_1.at(self.external.c.memory.get(sp)));
                                        {
                                            let temp: u16 = (v as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().red()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                        }
                                        if optimize == 0 {
                                            w = self.external.c.memory.get(gamma_from_1.at(w));
                                        }
                                        self.external.c.memory.set(sp, w);
                                        v = self.external.c.memory.get(gamma_to_1.at(self.external.c.memory.get(sp.at(1))));
                                        {
                                            let temp: u16 = (v as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().green()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                        }
                                        if optimize == 0 {
                                            w = self.external.c.memory.get(gamma_from_1.at(w));
                                        }
                                        self.external.c.memory.set(sp.at(1), w);
                                        v = self.external.c.memory.get(gamma_to_1.at(self.external.c.memory.get(sp.at(2))));
                                        {
                                            let temp: u16 = (v as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().blue()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            w = (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8;
                                        }
                                        if optimize == 0 {
                                            w = self.external.c.memory.get(gamma_from_1.at(w));
                                        }
                                        self.external.c.memory.set(sp.at(2), w);
                                    }
                                    i = i.wrapping_add(1);
                                    sp = sp.at(4);
                                }
                            } else {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let a: u8 = self.external.c.memory.get(sp.at(3));
                                    if a as i32 == 0 {
                                        self.external.c.memory.set(sp, self.external.c.memory.get(png_ptr.background().red()) as u8);
                                        self.external.c.memory.set(sp.at(1), self.external.c.memory.get(png_ptr.background().green()) as u8);
                                        self.external.c.memory.set(sp.at(2), self.external.c.memory.get(png_ptr.background().blue()) as u8);
                                    } else if (a as i32) < 255 {
                                        {
                                            let temp: u16 = (self.external.c.memory.get(sp) as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background().red()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            self.external.c.memory.set(sp, (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                                        }
                                        {
                                            let temp: u16 = (self.external.c.memory.get(sp.at(1)) as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background().green()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            self.external.c.memory.set(sp.at(1), (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                                        }
                                        {
                                            let temp: u16 = (self.external.c.memory.get(sp.at(2)) as u16 as i32).wrapping_mul(a as u16 as i32).wrapping_add((self.external.c.memory.get(png_ptr.background().blue()) as i32).wrapping_mul((255 - a as u16 as i32) as u16 as i32)).wrapping_add(128) as u16;
                                            self.external.c.memory.set(sp.at(2), (temp as i32 + (temp as i32 >> 8) >> 8 & 255) as u8);
                                        }
                                    }
                                    i = i.wrapping_add(1);
                                    sp = sp.at(4);
                                }
                            }
                        } else if !gamma_16.is_null() && !gamma_16_from_1.is_null() && !gamma_16_to_1.is_null() {
                            sp = row;
                            i = 0;
                            while i < row_width {
                                let a: u16 = (((self.external.c.memory.get(sp.at(6)) as u16 as i32) << 8) + self.external.c.memory.get(sp.at(7)) as u16 as i32) as u16;
                                if a as i32 == 65535 {
                                    let mut v: u16 = 0;
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(3)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp.at(2))));
                                    self.external.c.memory.set(sp.at(2), (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (v as i32 & 255) as u8);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16.at(self.external.c.memory.get(sp.at(5)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp.at(4))));
                                    self.external.c.memory.set(sp.at(4), (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (v as i32 & 255) as u8);
                                } else if a as i32 == 0 {
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().red()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().red()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(2), (self.external.c.memory.get(png_ptr.background().green()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (self.external.c.memory.get(png_ptr.background().green()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(4), (self.external.c.memory.get(png_ptr.background().blue()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (self.external.c.memory.get(png_ptr.background().blue()) as i32 & 255) as u8);
                                } else {
                                    let mut v: u16 = 0;
                                    let mut w: u16 = 0;
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_to_1.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    {
                                        let temp: u32 = (v as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().red()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        w = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    if optimize == 0 {
                                        w = self.external.c.memory.get(self.external.c.memory.get(gamma_16_from_1.at((w as i32 & 255) >> gamma_shift)).at(w as i32 >> 8));
                                    }
                                    self.external.c.memory.set(sp, (w as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (w as i32 & 255) as u8);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_to_1.at(self.external.c.memory.get(sp.at(3)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp.at(2))));
                                    {
                                        let temp: u32 = (v as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().green()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        w = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    if optimize == 0 {
                                        w = self.external.c.memory.get(self.external.c.memory.get(gamma_16_from_1.at((w as i32 & 255) >> gamma_shift)).at(w as i32 >> 8));
                                    }
                                    self.external.c.memory.set(sp.at(2), (w as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (w as i32 & 255) as u8);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_to_1.at(self.external.c.memory.get(sp.at(5)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp.at(4))));
                                    {
                                        let temp: u32 = (v as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background_1().blue()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        w = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    if optimize == 0 {
                                        w = self.external.c.memory.get(self.external.c.memory.get(gamma_16_from_1.at((w as i32 & 255) >> gamma_shift)).at(w as i32 >> 8));
                                    }
                                    self.external.c.memory.set(sp.at(4), (w as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (w as i32 & 255) as u8);
                                }
                                i = i.wrapping_add(1);
                                sp = sp.at(8);
                            }
                        } else {
                            sp = row;
                            i = 0;
                            while i < row_width {
                                let a: u16 = (((self.external.c.memory.get(sp.at(6)) as u16 as i32) << 8) + self.external.c.memory.get(sp.at(7)) as u16 as i32) as u16;
                                if a as i32 == 0 {
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(png_ptr.background().red()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (self.external.c.memory.get(png_ptr.background().red()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(2), (self.external.c.memory.get(png_ptr.background().green()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (self.external.c.memory.get(png_ptr.background().green()) as i32 & 255) as u8);
                                    self.external.c.memory.set(sp.at(4), (self.external.c.memory.get(png_ptr.background().blue()) as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (self.external.c.memory.get(png_ptr.background().blue()) as i32 & 255) as u8);
                                } else if (a as i32) < 65535 {
                                    let mut v: u16 = 0;
                                    let r: u16 = (((self.external.c.memory.get(sp) as i32) << 8) + self.external.c.memory.get(sp.at(1)) as i32) as u16;
                                    let g: u16 = (((self.external.c.memory.get(sp.at(2)) as i32) << 8) + self.external.c.memory.get(sp.at(3)) as i32) as u16;
                                    let b: u16 = (((self.external.c.memory.get(sp.at(4)) as i32) << 8) + self.external.c.memory.get(sp.at(5)) as i32) as u16;
                                    {
                                        let temp: u32 = (r as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background().red()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        v = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    {
                                        let temp: u32 = (g as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background().green()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        v = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    self.external.c.memory.set(sp.at(2), (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(3), (v as i32 & 255) as u8);
                                    {
                                        let temp: u32 = (b as u32).wrapping_mul(a as u32).wrapping_add((self.external.c.memory.get(png_ptr.background().blue()) as u32).wrapping_mul(65535_u32.wrapping_sub(a as u32))).wrapping_add(32768);
                                        v = (65535 & temp.wrapping_add(temp >> 16) >> 16) as u16;
                                    }
                                    self.external.c.memory.set(sp.at(4), (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(5), (v as i32 & 255) as u8);
                                }
                                i = i.wrapping_add(1);
                                sp = sp.at(8);
                            }
                        }
                        break 'select_2;
                    }
                }
                _ => {

                }
            }
        }
    }

    fn png_do_gamma(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, png_ptr: Ptr<PngStructDef>) {
        let gamma_table: Ptr<u8> = self.external.c.memory.get(png_ptr.gamma_table());
        let gamma_16_table: Ptr<Ptr<u16>> = self.external.c.memory.get(png_ptr.gamma_16_table());
        let gamma_shift: i32 = self.external.c.memory.get(png_ptr.gamma_shift());
        let mut sp: Ptr<u8> = Ptr::null();
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        if (self.external.c.memory.get(row_info.bit_depth()) as i32) <= 8 && !gamma_table.is_null() || self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 && !gamma_16_table.is_null() {
            'select: {
                match self.external.c.memory.get(row_info.color_type()) as i32 {
                    2 => {
                        {
                            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    i = i.wrapping_add(1);
                                }
                            } else {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let mut v: u16 = 0;
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(2);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(2);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(2);
                                    i = i.wrapping_add(1);
                                }
                            }
                            break 'select;
                        }
                    }
                    6 => {
                        {
                            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    sp = sp.at(1);
                                    i = i.wrapping_add(1);
                                }
                            } else {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let mut v: u16 = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(2);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(2);
                                    v = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(4);
                                    i = i.wrapping_add(1);
                                }
                            }
                            break 'select;
                        }
                    }
                    4 => {
                        {
                            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(2);
                                    i = i.wrapping_add(1);
                                }
                            } else {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let v: u16 = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(4);
                                    i = i.wrapping_add(1);
                                }
                            }
                            break 'select;
                        }
                    }
                    0 => {
                        {
                            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 2 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let a: i32 = self.external.c.memory.get(sp) as i32 & 192;
                                    let b: i32 = self.external.c.memory.get(sp) as i32 & 48;
                                    let c: i32 = self.external.c.memory.get(sp) as i32 & 12;
                                    let d: i32 = self.external.c.memory.get(sp) as i32 & 3;
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(gamma_table.at(a | a >> 2 | a >> 4 | a >> 6)) as i32 & 192 | self.external.c.memory.get(gamma_table.at(b << 2 | b | b >> 2 | b >> 4)) as i32 >> 2 & 48 | self.external.c.memory.get(gamma_table.at(c << 4 | c << 2 | c | c >> 2)) as i32 >> 4 & 12 | self.external.c.memory.get(gamma_table.at(d << 6 | d << 4 | d << 2 | d)) as i32 >> 6) as u8);
                                    sp = sp.at(1);
                                    i = i.wrapping_add(4);
                                }
                            }
                            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 4 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let msb: i32 = self.external.c.memory.get(sp) as i32 & 240;
                                    let lsb: i32 = self.external.c.memory.get(sp) as i32 & 15;
                                    self.external.c.memory.set(sp, (self.external.c.memory.get(gamma_table.at(msb | msb >> 4)) as i32 & 240 | self.external.c.memory.get(gamma_table.at(lsb << 4 | lsb)) as i32 >> 4) as u8);
                                    sp = sp.at(1);
                                    i = i.wrapping_add(2);
                                }
                            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    self.external.c.memory.set(sp, self.external.c.memory.get(gamma_table.at(self.external.c.memory.get(sp))));
                                    sp = sp.at(1);
                                    i = i.wrapping_add(1);
                                }
                            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                                sp = row;
                                i = 0;
                                while i < row_width {
                                    let v: u16 = self.external.c.memory.get(self.external.c.memory.get(gamma_16_table.at(self.external.c.memory.get(sp.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(sp)));
                                    self.external.c.memory.set(sp, (v as i32 >> 8 & 255) as u8);
                                    self.external.c.memory.set(sp.at(1), (v as i32 & 255) as u8);
                                    sp = sp.at(2);
                                    i = i.wrapping_add(1);
                                }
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

    pub(crate) fn png_do_encode_alpha(&mut self, row_info: Ptr<PngRowInfoStruct>, mut row: Ptr<u8>, png_ptr: Ptr<PngStructDef>) {
        let mut row_width: u32 = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.color_type()) as i32 & 4 != 0 {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let table: Ptr<u8> = self.external.c.memory.get(png_ptr.gamma_from_1());
                if !table.is_null() {
                    let step: i32 = if self.external.c.memory.get(row_info.color_type()) as i32 & 2 != 0 { 4 } else { 2 };
                    row = row.at(step - 1);
                    while row_width > 0 {
                        self.external.c.memory.set(row, self.external.c.memory.get(table.at(self.external.c.memory.get(row))));
                        row_width = row_width.wrapping_sub(1);
                        row = row.at(step);
                    }
                    return;
                }
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                let table: Ptr<Ptr<u16>> = self.external.c.memory.get(png_ptr.gamma_16_from_1());
                let gamma_shift: i32 = self.external.c.memory.get(png_ptr.gamma_shift());
                if !table.is_null() {
                    let step: i32 = if self.external.c.memory.get(row_info.color_type()) as i32 & 2 != 0 { 8 } else { 4 };
                    row = row.at(step - 2);
                    while row_width > 0 {
                        let mut v: u16 = 0;
                        v = self.external.c.memory.get(self.external.c.memory.get(table.at(self.external.c.memory.get(row.at(1)) as i32 >> gamma_shift)).at(self.external.c.memory.get(row)));
                        self.external.c.memory.set(row, (v as i32 >> 8 & 255) as u8);
                        self.external.c.memory.set(row.at(1), (v as i32 & 255) as u8);
                        row_width = row_width.wrapping_sub(1);
                        row = row.at(step);
                    }
                    return;
                }
            }
        }
        self.png_warning(png_ptr, c!(b"png_do_encode_alpha: unexpected call"));
    }

    fn png_do_expand_palette(&mut self, png_ptr: Ptr<PngStructDef>, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, palette: Ptr<PngColorStruct>, trans_alpha: Ptr<u8>, num_trans: i32) {
        let mut shift: i32 = 0;
        let mut value: i32 = 0;
        let mut sp: Ptr<u8> = Ptr::null();
        let mut dp: Ptr<u8> = Ptr::null();
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.color_type()) as i32 == 3 {
            if (self.external.c.memory.get(row_info.bit_depth()) as i32) < 8 {
                'select: {
                    match self.external.c.memory.get(row_info.bit_depth()) as i32 {
                        1 => {
                            {
                                sp = row.at((row_width.wrapping_sub(1) >> 3) as u64);
                                dp = row.at(row_width as u64).at(-1);
                                shift = 7 - (row_width.wrapping_add(7) & 7) as i32;
                                i = 0;
                                while i < row_width {
                                    if self.external.c.memory.get(sp) as i32 >> shift & 1 != 0 {
                                        self.external.c.memory.set(dp, 1);
                                    } else {
                                        self.external.c.memory.set(dp, 0);
                                    }
                                    if shift == 7 {
                                        shift = 0;
                                        sp = sp.at(-1);
                                    } else {
                                        shift += 1;
                                    }
                                    dp = dp.at(-1);
                                    i = i.wrapping_add(1);
                                }
                                break 'select;
                            }
                        }
                        2 => {
                            {
                                sp = row.at((row_width.wrapping_sub(1) >> 2) as u64);
                                dp = row.at(row_width as u64).at(-1);
                                shift = (3_u32.wrapping_sub(row_width.wrapping_add(3) & 3) << 1) as i32;
                                i = 0;
                                while i < row_width {
                                    value = self.external.c.memory.get(sp) as i32 >> shift & 3;
                                    self.external.c.memory.set(dp, value as u8);
                                    if shift == 6 {
                                        shift = 0;
                                        sp = sp.at(-1);
                                    } else {
                                        shift += 2;
                                    }
                                    dp = dp.at(-1);
                                    i = i.wrapping_add(1);
                                }
                                break 'select;
                            }
                        }
                        4 => {
                            {
                                sp = row.at((row_width.wrapping_sub(1) >> 1) as u64);
                                dp = row.at(row_width as u64).at(-1);
                                shift = ((row_width & 1) << 2) as i32;
                                i = 0;
                                while i < row_width {
                                    value = self.external.c.memory.get(sp) as i32 >> shift & 15;
                                    self.external.c.memory.set(dp, value as u8);
                                    if shift == 4 {
                                        shift = 0;
                                        sp = sp.at(-1);
                                    } else {
                                        shift += 4;
                                    }
                                    dp = dp.at(-1);
                                    i = i.wrapping_add(1);
                                }
                                break 'select;
                            }
                        }
                        _ => {

                        }
                    }
                }
                self.external.c.memory.set(row_info.bit_depth(), 8);
                self.external.c.memory.set(row_info.pixel_depth(), 8);
                self.external.c.memory.set(row_info.rowbytes(), row_width as u64);
            }
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                {
                    if num_trans > 0 {
                        sp = row.at(row_width as u64).at(-1);
                        dp = row.at((row_width as u64) << 2).at(-1);
                        i = 0;
                        while i < row_width {
                            if self.external.c.memory.get(sp) as i32 >= num_trans {
                                let old = dp;
                                dp = old.at(-1);
                                self.external.c.memory.set(old, 255);
                            } else {
                                let old_2 = dp;
                                dp = old_2.at(-1);
                                self.external.c.memory.set(old_2, self.external.c.memory.get(trans_alpha.at(self.external.c.memory.get(sp))));
                            }
                            let old_3 = dp;
                            dp = old_3.at(-1);
                            self.external.c.memory.set(old_3, self.external.c.memory.get(palette.at(self.external.c.memory.get(sp)).blue()));
                            let old_4 = dp;
                            dp = old_4.at(-1);
                            self.external.c.memory.set(old_4, self.external.c.memory.get(palette.at(self.external.c.memory.get(sp)).green()));
                            let old_5 = dp;
                            dp = old_5.at(-1);
                            self.external.c.memory.set(old_5, self.external.c.memory.get(palette.at(self.external.c.memory.get(sp)).red()));
                            sp = sp.at(-1);
                            i = i.wrapping_add(1);
                        }
                        self.external.c.memory.set(row_info.bit_depth(), 8);
                        self.external.c.memory.set(row_info.pixel_depth(), 32);
                        self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(4) as u64);
                        self.external.c.memory.set(row_info.color_type(), 6);
                        self.external.c.memory.set(row_info.channels(), 4);
                    } else {
                        sp = row.at(row_width as u64).at(-1);
                        dp = row.at(row_width.wrapping_mul(3) as u64).at(-1);
                        i = 0;
                        while i < row_width {
                            let old_6 = dp;
                            dp = old_6.at(-1);
                            self.external.c.memory.set(old_6, self.external.c.memory.get(palette.at(self.external.c.memory.get(sp)).blue()));
                            let old_7 = dp;
                            dp = old_7.at(-1);
                            self.external.c.memory.set(old_7, self.external.c.memory.get(palette.at(self.external.c.memory.get(sp)).green()));
                            let old_8 = dp;
                            dp = old_8.at(-1);
                            self.external.c.memory.set(old_8, self.external.c.memory.get(palette.at(self.external.c.memory.get(sp)).red()));
                            sp = sp.at(-1);
                            i = i.wrapping_add(1);
                        }
                        self.external.c.memory.set(row_info.bit_depth(), 8);
                        self.external.c.memory.set(row_info.pixel_depth(), 24);
                        self.external.c.memory.set(row_info.rowbytes(), row_width.wrapping_mul(3) as u64);
                        self.external.c.memory.set(row_info.color_type(), 2);
                        self.external.c.memory.set(row_info.channels(), 3);
                    }
                }
            }
        }
    }

    fn png_do_expand(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, trans_color: Ptr<PngColor16Struct>) {
        let mut shift: i32 = 0;
        let mut value: i32 = 0;
        let mut sp: Ptr<u8> = Ptr::null();
        let mut dp: Ptr<u8> = Ptr::null();
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.color_type()) as i32 == 0 {
            let mut gray: u32 = (if !trans_color.is_null() { self.external.c.memory.get(trans_color.gray()) as i32 } else { 0 }) as u32;
            if (self.external.c.memory.get(row_info.bit_depth()) as i32) < 8 {
                'select: {
                    match self.external.c.memory.get(row_info.bit_depth()) as i32 {
                        1 => {
                            {
                                gray = (gray & 1).wrapping_mul(255);
                                sp = row.at((row_width.wrapping_sub(1) >> 3) as u64);
                                dp = row.at(row_width as u64).at(-1);
                                shift = 7 - (row_width.wrapping_add(7) & 7) as i32;
                                i = 0;
                                while i < row_width {
                                    if self.external.c.memory.get(sp) as i32 >> shift & 1 != 0 {
                                        self.external.c.memory.set(dp, 255);
                                    } else {
                                        self.external.c.memory.set(dp, 0);
                                    }
                                    if shift == 7 {
                                        shift = 0;
                                        sp = sp.at(-1);
                                    } else {
                                        shift += 1;
                                    }
                                    dp = dp.at(-1);
                                    i = i.wrapping_add(1);
                                }
                                break 'select;
                            }
                        }
                        2 => {
                            {
                                gray = (gray & 3).wrapping_mul(85);
                                sp = row.at((row_width.wrapping_sub(1) >> 2) as u64);
                                dp = row.at(row_width as u64).at(-1);
                                shift = (3_u32.wrapping_sub(row_width.wrapping_add(3) & 3) << 1) as i32;
                                i = 0;
                                while i < row_width {
                                    value = self.external.c.memory.get(sp) as i32 >> shift & 3;
                                    self.external.c.memory.set(dp, (value | value << 2 | value << 4 | value << 6) as u8);
                                    if shift == 6 {
                                        shift = 0;
                                        sp = sp.at(-1);
                                    } else {
                                        shift += 2;
                                    }
                                    dp = dp.at(-1);
                                    i = i.wrapping_add(1);
                                }
                                break 'select;
                            }
                        }
                        4 => {
                            {
                                gray = (gray & 15).wrapping_mul(17);
                                sp = row.at((row_width.wrapping_sub(1) >> 1) as u64);
                                dp = row.at(row_width as u64).at(-1);
                                shift = (1_u32.wrapping_sub(row_width.wrapping_add(1) & 1) << 2) as i32;
                                i = 0;
                                while i < row_width {
                                    value = self.external.c.memory.get(sp) as i32 >> shift & 15;
                                    self.external.c.memory.set(dp, (value | value << 4) as u8);
                                    if shift == 4 {
                                        shift = 0;
                                        sp = sp.at(-1);
                                    } else {
                                        shift = 4;
                                    }
                                    dp = dp.at(-1);
                                    i = i.wrapping_add(1);
                                }
                                break 'select;
                            }
                        }
                        _ => {

                        }
                    }
                }
                self.external.c.memory.set(row_info.bit_depth(), 8);
                self.external.c.memory.set(row_info.pixel_depth(), 8);
                self.external.c.memory.set(row_info.rowbytes(), row_width as u64);
            }
            if !trans_color.is_null() {
                if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                    gray = gray & 255;
                    sp = row.at(row_width as u64).at(-1);
                    dp = row.at((row_width as u64) << 1).at(-1);
                    i = 0;
                    while i < row_width {
                        if self.external.c.memory.get(sp) as u32 & 255 == gray {
                            let old = dp;
                            dp = old.at(-1);
                            self.external.c.memory.set(old, 0);
                        } else {
                            let old_2 = dp;
                            dp = old_2.at(-1);
                            self.external.c.memory.set(old_2, 255);
                        }
                        let old_3 = sp;
                        sp = old_3.at(-1);
                        let old_4 = dp;
                        dp = old_4.at(-1);
                        self.external.c.memory.set(old_4, self.external.c.memory.get(old_3));
                        i = i.wrapping_add(1);
                    }
                } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                    let gray_high: u32 = gray >> 8 & 255;
                    let gray_low: u32 = gray & 255;
                    sp = row.at(self.external.c.memory.get(row_info.rowbytes())).at(-1);
                    dp = row.at(self.external.c.memory.get(row_info.rowbytes()) << 1).at(-1);
                    i = 0;
                    while i < row_width {
                        if self.external.c.memory.get(sp.at(-1)) as u32 & 255 == gray_high && self.external.c.memory.get(sp) as u32 & 255 == gray_low {
                            let old_5 = dp;
                            dp = old_5.at(-1);
                            self.external.c.memory.set(old_5, 0);
                            let old_6 = dp;
                            dp = old_6.at(-1);
                            self.external.c.memory.set(old_6, 0);
                        } else {
                            let old_7 = dp;
                            dp = old_7.at(-1);
                            self.external.c.memory.set(old_7, 255);
                            let old_8 = dp;
                            dp = old_8.at(-1);
                            self.external.c.memory.set(old_8, 255);
                        }
                        let old_9 = sp;
                        sp = old_9.at(-1);
                        let old_10 = dp;
                        dp = old_10.at(-1);
                        self.external.c.memory.set(old_10, self.external.c.memory.get(old_9));
                        let old_11 = sp;
                        sp = old_11.at(-1);
                        let old_12 = dp;
                        dp = old_12.at(-1);
                        self.external.c.memory.set(old_12, self.external.c.memory.get(old_11));
                        i = i.wrapping_add(1);
                    }
                }
                self.external.c.memory.set(row_info.color_type(), 4);
                self.external.c.memory.set(row_info.channels(), 2);
                self.external.c.memory.set(row_info.pixel_depth(), ((self.external.c.memory.get(row_info.bit_depth()) as i32) << 1) as u8);
                self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
            }
        } else if self.external.c.memory.get(row_info.color_type()) as i32 == 2 && !trans_color.is_null() {
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let red: u8 = (self.external.c.memory.get(trans_color.red()) as i32 & 255) as u8;
                let green: u8 = (self.external.c.memory.get(trans_color.green()) as i32 & 255) as u8;
                let blue: u8 = (self.external.c.memory.get(trans_color.blue()) as i32 & 255) as u8;
                sp = row.at(self.external.c.memory.get(row_info.rowbytes())).at(-1);
                dp = row.at((row_width as u64) << 2).at(-1);
                i = 0;
                while i < row_width {
                    if self.external.c.memory.get(sp.at(-2)) as i32 == red as i32 && self.external.c.memory.get(sp.at(-1)) as i32 == green as i32 && self.external.c.memory.get(sp) as i32 == blue as i32 {
                        let old_13 = dp;
                        dp = old_13.at(-1);
                        self.external.c.memory.set(old_13, 0);
                    } else {
                        let old_14 = dp;
                        dp = old_14.at(-1);
                        self.external.c.memory.set(old_14, 255);
                    }
                    let old_15 = sp;
                    sp = old_15.at(-1);
                    let old_16 = dp;
                    dp = old_16.at(-1);
                    self.external.c.memory.set(old_16, self.external.c.memory.get(old_15));
                    let old_17 = sp;
                    sp = old_17.at(-1);
                    let old_18 = dp;
                    dp = old_18.at(-1);
                    self.external.c.memory.set(old_18, self.external.c.memory.get(old_17));
                    let old_19 = sp;
                    sp = old_19.at(-1);
                    let old_20 = dp;
                    dp = old_20.at(-1);
                    self.external.c.memory.set(old_20, self.external.c.memory.get(old_19));
                    i = i.wrapping_add(1);
                }
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                let red_high: u8 = (self.external.c.memory.get(trans_color.red()) as i32 >> 8 & 255) as u8;
                let green_high: u8 = (self.external.c.memory.get(trans_color.green()) as i32 >> 8 & 255) as u8;
                let blue_high: u8 = (self.external.c.memory.get(trans_color.blue()) as i32 >> 8 & 255) as u8;
                let red_low: u8 = (self.external.c.memory.get(trans_color.red()) as i32 & 255) as u8;
                let green_low: u8 = (self.external.c.memory.get(trans_color.green()) as i32 & 255) as u8;
                let blue_low: u8 = (self.external.c.memory.get(trans_color.blue()) as i32 & 255) as u8;
                sp = row.at(self.external.c.memory.get(row_info.rowbytes())).at(-1);
                dp = row.at((row_width as u64) << 3).at(-1);
                i = 0;
                while i < row_width {
                    if self.external.c.memory.get(sp.at(-5)) as i32 == red_high as i32 && self.external.c.memory.get(sp.at(-4)) as i32 == red_low as i32 && self.external.c.memory.get(sp.at(-3)) as i32 == green_high as i32 && self.external.c.memory.get(sp.at(-2)) as i32 == green_low as i32 && self.external.c.memory.get(sp.at(-1)) as i32 == blue_high as i32 && self.external.c.memory.get(sp) as i32 == blue_low as i32 {
                        let old_21 = dp;
                        dp = old_21.at(-1);
                        self.external.c.memory.set(old_21, 0);
                        let old_22 = dp;
                        dp = old_22.at(-1);
                        self.external.c.memory.set(old_22, 0);
                    } else {
                        let old_23 = dp;
                        dp = old_23.at(-1);
                        self.external.c.memory.set(old_23, 255);
                        let old_24 = dp;
                        dp = old_24.at(-1);
                        self.external.c.memory.set(old_24, 255);
                    }
                    let old_25 = sp;
                    sp = old_25.at(-1);
                    let old_26 = dp;
                    dp = old_26.at(-1);
                    self.external.c.memory.set(old_26, self.external.c.memory.get(old_25));
                    let old_27 = sp;
                    sp = old_27.at(-1);
                    let old_28 = dp;
                    dp = old_28.at(-1);
                    self.external.c.memory.set(old_28, self.external.c.memory.get(old_27));
                    let old_29 = sp;
                    sp = old_29.at(-1);
                    let old_30 = dp;
                    dp = old_30.at(-1);
                    self.external.c.memory.set(old_30, self.external.c.memory.get(old_29));
                    let old_31 = sp;
                    sp = old_31.at(-1);
                    let old_32 = dp;
                    dp = old_32.at(-1);
                    self.external.c.memory.set(old_32, self.external.c.memory.get(old_31));
                    let old_33 = sp;
                    sp = old_33.at(-1);
                    let old_34 = dp;
                    dp = old_34.at(-1);
                    self.external.c.memory.set(old_34, self.external.c.memory.get(old_33));
                    let old_35 = sp;
                    sp = old_35.at(-1);
                    let old_36 = dp;
                    dp = old_36.at(-1);
                    self.external.c.memory.set(old_36, self.external.c.memory.get(old_35));
                    i = i.wrapping_add(1);
                }
            }
            self.external.c.memory.set(row_info.color_type(), 6);
            self.external.c.memory.set(row_info.channels(), 4);
            self.external.c.memory.set(row_info.pixel_depth(), ((self.external.c.memory.get(row_info.bit_depth()) as i32) << 2) as u8);
            self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        }
    }

    fn png_do_expand_16(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 && self.external.c.memory.get(row_info.color_type()) as i32 != 3 {
            let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
            let mut dp: Ptr<u8> = sp.at(self.external.c.memory.get(row_info.rowbytes()));
            while dp > sp {
                sp = sp.at(-1);
                let value = self.external.c.memory.get(sp);
                self.external.c.memory.set(dp.at(-1), value);
                self.external.c.memory.set(dp.at(-2), value);
                dp = dp.at(-2);
            }
            self.external.c.memory.set(row_info.rowbytes(), self.external.c.memory.get(row_info.rowbytes()).wrapping_mul(2));
            self.external.c.memory.set(row_info.bit_depth(), 16);
            self.external.c.memory.set(row_info.pixel_depth(), (self.external.c.memory.get(row_info.channels()) as i32).wrapping_mul(16) as u8);
        }
    }

    pub(crate) fn png_do_quantize(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, palette_lookup: Ptr<u8>, quantize_lookup: Ptr<u8>) {
        let mut sp: Ptr<u8> = Ptr::null();
        let mut dp: Ptr<u8> = Ptr::null();
        let mut i: u32 = 0;
        let row_width: u32 = self.external.c.memory.get(row_info.width());
        if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
            if self.external.c.memory.get(row_info.color_type()) as i32 == 2 && !palette_lookup.is_null() {
                let mut r: i32 = 0;
                let mut g: i32 = 0;
                let mut b: i32 = 0;
                let mut p: i32 = 0;
                sp = row;
                dp = row;
                i = 0;
                while i < row_width {
                    let old = sp;
                    sp = old.at(1);
                    r = self.external.c.memory.get(old) as i32;
                    let old_2 = sp;
                    sp = old_2.at(1);
                    g = self.external.c.memory.get(old_2) as i32;
                    let old_3 = sp;
                    sp = old_3.at(1);
                    b = self.external.c.memory.get(old_3) as i32;
                    p = (r >> 3 & 31) << 10 | (g >> 3 & 31) << 5 | b >> 3 & 31;
                    let old_4 = dp;
                    dp = old_4.at(1);
                    self.external.c.memory.set(old_4, self.external.c.memory.get(palette_lookup.at(p)));
                    i = i.wrapping_add(1);
                }
                self.external.c.memory.set(row_info.color_type(), 3);
                self.external.c.memory.set(row_info.channels(), 1);
                self.external.c.memory.set(row_info.pixel_depth(), self.external.c.memory.get(row_info.bit_depth()));
                self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
            } else if self.external.c.memory.get(row_info.color_type()) as i32 == 6 && !palette_lookup.is_null() {
                let mut r: i32 = 0;
                let mut g: i32 = 0;
                let mut b: i32 = 0;
                let mut p: i32 = 0;
                sp = row;
                dp = row;
                i = 0;
                while i < row_width {
                    let old_5 = sp;
                    sp = old_5.at(1);
                    r = self.external.c.memory.get(old_5) as i32;
                    let old_6 = sp;
                    sp = old_6.at(1);
                    g = self.external.c.memory.get(old_6) as i32;
                    let old_7 = sp;
                    sp = old_7.at(1);
                    b = self.external.c.memory.get(old_7) as i32;
                    sp = sp.at(1);
                    p = (r >> 3 & 31) << 10 | (g >> 3 & 31) << 5 | b >> 3 & 31;
                    let old_8 = dp;
                    dp = old_8.at(1);
                    self.external.c.memory.set(old_8, self.external.c.memory.get(palette_lookup.at(p)));
                    i = i.wrapping_add(1);
                }
                self.external.c.memory.set(row_info.color_type(), 3);
                self.external.c.memory.set(row_info.channels(), 1);
                self.external.c.memory.set(row_info.pixel_depth(), self.external.c.memory.get(row_info.bit_depth()));
                self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (row_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
            } else if self.external.c.memory.get(row_info.color_type()) as i32 == 3 && !quantize_lookup.is_null() {
                sp = row;
                i = 0;
                while i < row_width {
                    self.external.c.memory.set(sp, self.external.c.memory.get(quantize_lookup.at(self.external.c.memory.get(sp))));
                    i = i.wrapping_add(1);
                    sp = sp.at(1);
                }
            }
        }
    }

    pub(crate) fn png_do_read_transformations(&mut self, png_ptr: Ptr<PngStructDef>, row_info: Ptr<PngRowInfoStruct>) {
        if self.external.c.memory.get(png_ptr.row_buf()).is_null() {
            self.png_error(png_ptr, c!(b"NULL row buffer"));
        }
        if self.external.c.memory.get(png_ptr.flags()) & 16384 != 0 && self.external.c.memory.get(png_ptr.flags()) & 64 == 0 {
            self.png_error(png_ptr, c!(b"Uninitialized row"));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 {
            if self.external.c.memory.get(row_info.color_type()) as i32 == 3 {
                self.png_do_expand_palette(png_ptr, row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), self.external.c.memory.get(png_ptr.palette()), self.external.c.memory.get(png_ptr.trans_alpha()), self.external.c.memory.get(png_ptr.num_trans()) as i32);
            } else if self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 33554432 != 0 {
                self.png_do_expand(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), png_ptr.trans_color());
            } else {
                self.png_do_expand(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), Ptr::null());
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 262144 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 128 == 0 && (self.external.c.memory.get(row_info.color_type()) as i32 == 6 || self.external.c.memory.get(row_info.color_type()) as i32 == 4) {
            self.png_do_strip_channel(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), 0);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 6291456 != 0 {
            let rgb_error: i32 = self.png_do_rgb_to_gray(png_ptr, row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
            if rgb_error != 0 {
                self.external.c.memory.set(png_ptr.rgb_to_gray_status(), 1);
                if self.external.c.memory.get(png_ptr.transformations()) & 6291456 == 4194304 {
                    self.png_warning(png_ptr, c!(b"png_do_rgb_to_gray found nongray pixel"));
                }
                if self.external.c.memory.get(png_ptr.transformations()) & 6291456 == 2097152 {
                    self.png_error(png_ptr, c!(b"png_do_rgb_to_gray found nongray pixel"));
                }
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 16384 != 0 && self.external.c.memory.get(png_ptr.mode()) & 2048 == 0 {
            self.png_do_gray_to_rgb(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 {
            self.png_do_compose(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), png_ptr);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 8192 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 6291456 == 0 && !(self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 && (self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 || self.external.c.memory.get(png_ptr.color_type()) as i32 & 4 != 0)) && self.external.c.memory.get(png_ptr.color_type()) as i32 != 3 {
            self.png_do_gamma(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), png_ptr);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 262144 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 128 != 0 && (self.external.c.memory.get(row_info.color_type()) as i32 == 6 || self.external.c.memory.get(row_info.color_type()) as i32 == 4) {
            self.png_do_strip_channel(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), 0);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 8388608 != 0 && self.external.c.memory.get(row_info.color_type()) as i32 & 4 != 0 {
            self.png_do_encode_alpha(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), png_ptr);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 67108864 != 0 {
            self.png_do_scale_16_to_8(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 1024 != 0 {
            self.png_do_chop(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 64 != 0 {
            self.png_do_quantize(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), self.external.c.memory.get(png_ptr.palette_lookup()), self.external.c.memory.get(png_ptr.quantize_index()));
            if self.external.c.memory.get(row_info.rowbytes()) == 0 {
                self.png_error(png_ptr, c!(b"png_do_quantize returned rowbytes=0"));
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 512 != 0 {
            self.png_do_expand_16(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 16384 != 0 && self.external.c.memory.get(png_ptr.mode()) & 2048 != 0 {
            self.png_do_gray_to_rgb(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 32 != 0 {
            self.png_do_invert(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 524288 != 0 {
            self.png_do_read_invert_alpha(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 8 != 0 {
            self.png_do_unshift(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), png_ptr.shift());
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 4 != 0 {
            self.png_do_unpack(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(row_info.color_type()) as i32 == 3 && self.external.c.memory.get(png_ptr.num_palette_max()) >= 0 {
            self.png_do_check_palette_indexes(png_ptr, row_info);
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 1 != 0 {
            self.png_do_bgr(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 65536 != 0 {
            self.png_do_packswap(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 32768 != 0 {
            self.png_do_read_filler(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), self.external.c.memory.get(png_ptr.filler()) as u32, self.external.c.memory.get(png_ptr.flags()));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 131072 != 0 {
            self.png_do_read_swap_alpha(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 16 != 0 {
            self.png_do_swap(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 1048576 != 0 {
            if !self.external.c.memory.get(png_ptr.read_user_transform_fn()).is_null() {
                self.call_15(self.external.c.memory.get(png_ptr.read_user_transform_fn()), png_ptr, row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
            }
            if self.external.c.memory.get(png_ptr.user_transform_depth()) as i32 != 0 {
                self.external.c.memory.set(row_info.bit_depth(), self.external.c.memory.get(png_ptr.user_transform_depth()));
            }
            if self.external.c.memory.get(png_ptr.user_transform_channels()) as i32 != 0 {
                self.external.c.memory.set(row_info.channels(), self.external.c.memory.get(png_ptr.user_transform_channels()));
            }
            self.external.c.memory.set(row_info.pixel_depth(), (self.external.c.memory.get(row_info.bit_depth()) as i32).wrapping_mul(self.external.c.memory.get(row_info.channels()) as i32) as u8);
            self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (self.external.c.memory.get(row_info.width()) as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (self.external.c.memory.get(row_info.width()) as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        }
    }
}
