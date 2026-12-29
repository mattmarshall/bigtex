//! Part 11: The big output switch
//!
//! # §112
//!
//! To complete the output process, we need a routine that takes the results
//! of `get_output` and feeds them to `send_out`, `send_val`, or `send_sign`.
//! This procedure ‘`send_the_output`’ will be invoked just once, as follows:
//!
//! # §115
//!
//! Please don’t ask how all of the following characters can actually get
//! through `TANGLE` outside of strings. It seems that `""""` and `"{"`
//! cannot actually occur at this point of the program, but they have
//! been included just in case `TANGLE` changes.
//!
//! If `TANGLE` is producing code for a Pascal compiler that uses ‘`(.`’
//! and ‘`.)`’ instead of square brackets (e.g., on machines with EBCDIC
//! code), one should remove `"["` and `"]"` from this list and put them into
//! the preceding module in the appropriate way. Similarly, some compilers
//! want ‘`^`’ to be converted to ‘`@`’.
//!
//! # §116
//!
//! Single-character identifiers represent themselves, while longer ones
//! appear in `byte_mem`. All must be converted to uppercase,
//! with underlines removed. Extremely long identifiers must be chopped.
//!
//! (Some Pascal compilers work with lowercase letters instead of
//! uppercase. If this module of `TANGLE` is changed, it’s also necessary
//! to change from uppercase to lowercase in the modules that are
//! listed in the index under “uppercase”.)
//!
//! # §117
//!
//! After sending a string, we need to look ahead at the next character, in order
//! to see if there were two consecutive single-quote marks. Afterwards we go to
//! `reswitch` to process the next character.
//!
//! # §118
//!
//! Sending a verbatim string is similar, but we don’t have to look ahead.
//!
//! # §119
//!
//! In order to encourage portable software, `TANGLE` complains
//! if the constants get dangerously close to the largest value representable
//! on a 32-bit computer (`2^31-1`).
//!
//! # §120
//!
//! The following code appears at label ‘`get_fraction`’, when we want to
//! scan to the end of a real constant. The first `k` characters of a fraction
//! have already been placed in `out_contrib`, and `cur_char` is the next character.
//!
//! # §121
//!
//! Some Pascal compilers do not recognize comments in braces, so the
//! comments must be delimited by ‘`(*`’ and ‘`*)`’.
//! In such cases the statement ‘`out_contrib[1]:="{"`’ that appears here should
//! be replaced by ‘`begin out_contrib[1]:="("; out_contrib[2]:="*"; incr(k); end`’, and a similar change should be made to
//! ‘`out_contrib[k]:="}"`’.
use super::*;
impl Tangle {
    /// A many-way switch is used to send the output:
    ///
    /// §113
    pub fn send_the_output(&mut self) {
        let mut cur_char: i32 = 0;
        let mut k: i32 = 0;
        let mut j: i32 = 0;
        let mut w: i32 = 0;
        let mut n: i32 = 0;
        while self.stack_ptr > 0 {
            'l22: {
                cur_char = self.get_output();
                'l21_loop: loop {
                    'l2: {
                        match cur_char {
                            0 => {}
                            65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76
                            | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88
                            | 89 | 90 => {
                                self.out_contrib[0] = cur_char as u8;
                                self.send_out(IDENT, 1);
                            }
                            97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107
                            | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117
                            | 118 | 119 | 120 | 121 | 122 => {
                                self.out_contrib[0] = (cur_char - 32) as u8;
                                self.send_out(IDENT, 1);
                            }
                            IDENTIFIER => {
                                k = 0;
                                j = self.byte_start[self.cur_val as usize] as i32;
                                w = self.cur_val % WW;
                                while k < MAX_ID_LENGTH
                                    && j < self.byte_start[(self.cur_val + WW) as usize] as i32
                                {
                                    k += 1;
                                    self.out_contrib[(k - 1) as usize] = self
                                        .byte_mem[w as usize][j as usize] as i32 as u8;
                                    j += 1;
                                    if self.out_contrib[(k - 1) as usize] as i32 >= 97 {
                                        self.out_contrib[(k - 1) as usize] = (self
                                            .out_contrib[(k - 1) as usize] as i32 - 32) as u8;
                                    } else if self.out_contrib[(k - 1) as usize] as i32 == 95 {
                                        k -= 1;
                                    }
                                }
                                self.send_out(IDENT, k);
                            }
                            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                                n = 0;
                                loop {
                                    cur_char -= 48;
                                    if n >= 214748364 {
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Constant too big");
                                        self.error();
                                    } else {
                                        n = 10 * n + cur_char;
                                    };
                                    cur_char = self.get_output();
                                    if cur_char > 57 || cur_char < 48 {
                                        break;
                                    }
                                };
                                self.send_val(n);
                                k = 0;
                                if cur_char == 101 {
                                    cur_char = 69;
                                }
                                if cur_char == 69 {
                                    break 'l2;
                                } else {
                                    continue 'l21_loop;
                                };
                            }
                            CHECK_SUM => {
                                self.send_val(self.pool_check_sum);
                            }
                            OCTAL => {
                                n = 0;
                                cur_char = 48;
                                loop {
                                    cur_char -= 48;
                                    if n >= 268435456 {
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Constant too big");
                                        self.error();
                                    } else {
                                        n = 8 * n + cur_char;
                                    };
                                    cur_char = self.get_output();
                                    if cur_char > 55 || cur_char < 48 {
                                        break;
                                    }
                                };
                                self.send_val(n);
                                continue 'l21_loop;
                            }
                            HEX => {
                                n = 0;
                                cur_char = 48;
                                loop {
                                    if cur_char >= 65 {
                                        cur_char -= 55;
                                    } else {
                                        cur_char -= 48;
                                    };
                                    if n >= 134217728 {
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Constant too big");
                                        self.error();
                                    } else {
                                        n = 16 * n + cur_char;
                                    };
                                    cur_char = self.get_output();
                                    if cur_char > 70 || cur_char < 48
                                        || cur_char > 57 && cur_char < 65
                                    {
                                        break;
                                    }
                                };
                                self.send_val(n);
                                continue 'l21_loop;
                            }
                            NUMBER => {
                                self.send_val(self.cur_val);
                            }
                            46 => {
                                k = 1;
                                self.out_contrib[0] = 46;
                                cur_char = self.get_output();
                                if cur_char == 46 {
                                    self.out_contrib[1] = 46;
                                    self.send_out(STR, 2);
                                } else if cur_char >= 48 && cur_char <= 57 {
                                    break 'l2;
                                } else {
                                    self.send_out(MISC, 46);
                                    continue 'l21_loop;
                                };
                            }
                            43 | 45 => {
                                self.send_sign(44 - cur_char);
                            }
                            AND_SIGN => {
                                self.out_contrib[0] = 65;
                                self.out_contrib[1] = 78;
                                self.out_contrib[2] = 68;
                                self.send_out(IDENT, 3);
                            }
                            NOT_SIGN => {
                                self.out_contrib[0] = 78;
                                self.out_contrib[1] = 79;
                                self.out_contrib[2] = 84;
                                self.send_out(IDENT, 3);
                            }
                            SET_ELEMENT_SIGN => {
                                self.out_contrib[0] = 73;
                                self.out_contrib[1] = 78;
                                self.send_out(IDENT, 2);
                            }
                            OR_SIGN => {
                                self.out_contrib[0] = 79;
                                self.out_contrib[1] = 82;
                                self.send_out(IDENT, 2);
                            }
                            LEFT_ARROW => {
                                self.out_contrib[0] = 58;
                                self.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            NOT_EQUAL => {
                                self.out_contrib[0] = 60;
                                self.out_contrib[1] = 62;
                                self.send_out(STR, 2);
                            }
                            LESS_OR_EQUAL => {
                                self.out_contrib[0] = 60;
                                self.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            GREATER_OR_EQUAL => {
                                self.out_contrib[0] = 62;
                                self.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            EQUIVALENCE_SIGN => {
                                self.out_contrib[0] = 61;
                                self.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            DOUBLE_DOT => {
                                self.out_contrib[0] = 46;
                                self.out_contrib[1] = 46;
                                self.send_out(STR, 2);
                            }
                            39 => {
                                k = 1;
                                self.out_contrib[0] = 39;
                                loop {
                                    if k < LINE_LENGTH {
                                        k += 1;
                                    }
                                    self.out_contrib[(k - 1) as usize] = self.get_output()
                                        as u8;
                                    if self.out_contrib[(k - 1) as usize] as i32 == 39
                                        || self.stack_ptr == 0
                                    {
                                        break;
                                    }
                                };
                                if k == LINE_LENGTH {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! String too long");
                                    self.error();
                                }
                                self.send_out(STR, k);
                                cur_char = self.get_output();
                                if cur_char == 39 {
                                    self.out_state = UNBREAKABLE;
                                }
                                continue 'l21_loop;
                            }
                            33 | 34 | 35 | 36 | 37 | 38 | 40 | 41 | 42 | 44 | 47 | 58
                            | 59 | 60 | 61 | 62 | 63 | 64 | 91 | 92 | 93 | 94 | 95 | 96
                            | 123 | 124 => {
                                self.send_out(MISC, cur_char);
                            }
                            BEGIN_COMMENT => {
                                if self.brace_level == 0 {
                                    self.send_out(MISC, 123);
                                } else {
                                    self.send_out(MISC, 91);
                                };
                                self.brace_level += 1;
                            }
                            END_COMMENT => {
                                if self.brace_level > 0 {
                                    self.brace_level -= 1;
                                    if self.brace_level == 0 {
                                        self.send_out(MISC, 125);
                                    } else {
                                        self.send_out(MISC, 93);
                                    };
                                } else {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! Extra @}");
                                    self.error();
                                };
                            }
                            MODULE_NUMBER => {
                                k = 2;
                                if self.brace_level == 0 {
                                    self.out_contrib[0] = 123;
                                } else {
                                    self.out_contrib[0] = 91;
                                };
                                if self.cur_val < 0 {
                                    self.out_contrib[(k - 1) as usize] = 58;
                                    self.cur_val = -self.cur_val;
                                    k += 1;
                                }
                                n = 10;
                                while self.cur_val >= n {
                                    n = 10 * n;
                                }
                                loop {
                                    n = n / 10;
                                    self.out_contrib[(k - 1) as usize] = (48 + self.cur_val / n)
                                        as u8;
                                    self.cur_val = self.cur_val % n;
                                    k += 1;
                                    if n == 1 {
                                        break;
                                    }
                                };
                                if self.out_contrib[1] as i32 != 58 {
                                    self.out_contrib[(k - 1) as usize] = 58;
                                    k += 1;
                                }
                                if self.brace_level == 0 {
                                    self.out_contrib[(k - 1) as usize] = 125;
                                } else {
                                    self.out_contrib[(k - 1) as usize] = 93;
                                };
                                self.send_out(STR, k);
                            }
                            JOIN => {
                                self.send_out(FRAC, 0);
                                self.out_state = UNBREAKABLE;
                            }
                            VERBATIM => {
                                k = 0;
                                loop {
                                    if k < LINE_LENGTH {
                                        k += 1;
                                    }
                                    self.out_contrib[(k - 1) as usize] = self.get_output()
                                        as u8;
                                    if self.out_contrib[(k - 1) as usize] as i32 == VERBATIM
                                        || self.stack_ptr == 0
                                    {
                                        break;
                                    }
                                };
                                if k == LINE_LENGTH {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! Verbatim string too long");
                                    self.error();
                                }
                                self.send_out(STR, k - 1);
                            }
                            FORCE_LINE => {
                                self.send_out(STR, 0);
                                while self.out_ptr > 0 {
                                    if self.out_ptr <= LINE_LENGTH {
                                        self.break_ptr = self.out_ptr;
                                    }
                                    self.flush_buffer();
                                }
                                self.out_state = MISC;
                            }
                            _ => {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Can't output ASCII code ");
                                self.term_out.write_int(cur_char, 1);
                                self.error();
                            }
                        };
                        break 'l22;
                    };
                    loop {
                        if k < LINE_LENGTH {
                            k += 1;
                        }
                        self.out_contrib[(k - 1) as usize] = cur_char as u8;
                        cur_char = self.get_output();
                        if self.out_contrib[(k - 1) as usize] as i32 == 69
                            && (cur_char == 43 || cur_char == 45)
                        {
                            if k < LINE_LENGTH {
                                k += 1;
                            }
                            self.out_contrib[(k - 1) as usize] = cur_char as u8;
                            cur_char = self.get_output();
                        } else if cur_char == 101 {
                            cur_char = 69;
                        }
                        if cur_char != 69 && (cur_char < 48 || cur_char > 57) {
                            break;
                        }
                    };
                    if k == LINE_LENGTH {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Fraction too long");
                        self.error();
                    }
                    self.send_out(FRAC, k);
                    continue 'l21_loop;
                };
            };
        }
    }
}
