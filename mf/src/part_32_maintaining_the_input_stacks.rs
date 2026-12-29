//! Part 32: Maintaining the input stacks
//!
//! # §647
//!
//! The following subroutines change the input status in commonly needed ways.
//!
//! First comes `push_input`, which stores the current state and creates a
//! new level (having, initially, the same properties as the old).
//!
//! # §648
//!
//! And of course what goes up must come down.
//!
//! # §657
//!
//! To get METAFONT’s whole input mechanism going, we perform the following
//! actions.
use super::*;
impl Mf {
    /// Here is a procedure that starts a new level of token-list input, given
    /// a token list `p` and its type `t`. If `t=macro`, the calling routine should
    /// set `name`, reset `loc`, and increase the macro’s reference count.
    ///
    /// §649
    pub fn begin_token_list(&mut self, mut p: i32, mut t: i32) {
        if self.input_ptr > self.max_in_stack {
            self.max_in_stack = self.input_ptr;
            if self.input_ptr == STACK_SIZE {
                self.overflow(614, STACK_SIZE);
            }
        }
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.input_ptr += 1;
        self.set_start(p);
        self.set_token_type(t);
        self.set_param_start(self.param_ptr);
        self.set_loc(p);
    }
    /// Leave a token-list input level.
    ///
    /// When a token list has been fully scanned, the following computations
    /// should be done as we leave that level of input.
    ///
    /// §650
    pub fn end_token_list(&mut self) {
        let mut p: i32 = 0;
        'l30: {
            if self.token_type() >= BACKED_UP {
                if self.token_type() <= INSERTED {
                    self.flush_token_list(self.start());
                    break 'l30;
                } else {
                    self.delete_mac_ref(self.start());
                };
            }
            while self.param_ptr > self.param_start() {
                self.param_ptr -= 1;
                p = self.param_stack[self.param_ptr as usize] as i32;
                if p != MEM_MIN {
                    if self.link(p) == 1 {
                        self.recycle_value(p);
                        self.free_node(p, VALUE_NODE_SIZE);
                    } else {
                        self.flush_token_list(p);
                    };
                }
            }
        };
        self.input_ptr -= 1;
        self.cur_input = self.input_stack[self.input_ptr as usize];
        if self.interrupt != 0 {
            self.pause_for_instructions();
        }
    }
    /// The contents of `cur_cmd,cur_mod,cur_sym` are placed into an equivalent
    /// token by the `cur_tok` routine.
    ///
    /// §651
    pub fn cur_tok(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut save_type: i32 = 0;
        let mut save_exp: i32 = 0;
        if self.cur_sym == 0 {
            if self.cur_cmd == CAPSULE_TOKEN {
                save_type = self.cur_type;
                save_exp = self.cur_exp;
                self.make_exp_copy(self.cur_mod);
                p = self.stash_cur_exp();
                self.set_link(p, MEM_MIN);
                self.cur_type = save_type;
                self.cur_exp = save_exp;
            } else {
                p = self.get_node(TOKEN_NODE_SIZE);
                self.set_value(p, self.cur_mod);
                self.set_name_type(p, TOKEN);
                if self.cur_cmd == NUMERIC_TOKEN {
                    self.set_type(p, KNOWN);
                } else {
                    self.set_type(p, STRING_TYPE);
                };
            };
        } else {
            p = self.avail;
            if p == MEM_MIN {
                p = self.get_avail();
            } else {
                self.avail = self.link(p);
                self.set_link(p, MEM_MIN);
            };
            self.set_info(p, self.cur_sym);
        };
        ret = p;
        ret
    }
    /// Undoes one token of input.
    ///
    /// Sometimes METAFONT has read too far and wants to “unscan” what it has
    /// seen. The `back_input` procedure takes care of this by putting the token
    /// just scanned back into the input stream, ready to be read again.
    /// If `cur_sym<>0`, the values of `cur_cmd` and `cur_mod` are irrelevant.
    ///
    /// §652
    pub fn back_input(&mut self) {
        let mut p: i32 = 0;
        p = self.cur_tok();
        while self.token_state() && self.loc() == MEM_MIN {
            self.end_token_list();
        }
        self.begin_token_list(p, BACKED_UP);
    }
    /// Back up one token and call `error`.
    ///
    /// The `back_error` routine is used when we want to restore or replace an
    /// offending token just before issuing an error message.  We disable interrupts
    /// during the call of `back_input` so that the help message won’t be lost.
    ///
    /// §653
    pub fn back_error(&mut self) {
        self.ok_to_interrupt = false;
        self.back_input();
        self.ok_to_interrupt = true;
        self.error();
    }
    /// Back up one inserted token and call `error`.
    ///
    /// §653
    pub fn ins_error(&mut self) {
        self.ok_to_interrupt = false;
        self.back_input();
        self.set_token_type(INSERTED);
        self.ok_to_interrupt = true;
        self.error();
    }
    /// The `begin_file_reading` procedure starts a new level of input for lines
    /// of characters to be read from a file, or as an insertion from the
    /// terminal. It does not take care of opening the file, nor does it set `loc`
    /// or `limit` or `line`.
    ///
    /// §654
    pub fn begin_file_reading(&mut self) {
        if self.in_open == MAX_IN_OPEN {
            self.overflow(615, MAX_IN_OPEN);
        }
        if self.first == BUF_SIZE {
            self.overflow(256, BUF_SIZE);
        }
        self.in_open += 1;
        if self.input_ptr > self.max_in_stack {
            self.max_in_stack = self.input_ptr;
            if self.input_ptr == STACK_SIZE {
                self.overflow(614, STACK_SIZE);
            }
        }
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.input_ptr += 1;
        self.set_index(self.in_open);
        self.line_stack[(self.index() - 1) as usize] = self.line;
        self.set_start(self.first);
        self.set_name(0);
    }
    /// Conversely, the variables must be downdated when such a level of input
    /// is finished:
    ///
    /// §655
    pub fn end_file_reading(&mut self) {
        self.first = self.start();
        self.line = self.line_stack[(self.index() - 1) as usize];
        if self.index() != self.in_open {
            self.confusion(616);
        }
        if self.name() > 2 {
            let mut t0 = take(&mut self.input_file[(self.index() - 1) as usize]);
            let r1 = self.a_close(&mut t0);
            self.input_file[(self.index() - 1) as usize] = t0;
            r1;
        }
        self.input_ptr -= 1;
        self.cur_input = self.input_stack[self.input_ptr as usize];
        self.in_open -= 1;
    }
    /// In order to keep the stack from overflowing during a long sequence of
    /// inserted ‘`show`’ commands, the following routine removes completed
    /// error-inserted lines from memory.
    ///
    /// §656
    pub fn clear_for_error_prompt(&mut self) {
        while self.file_state() && self.terminal_input() && self.input_ptr > 0
            && self.loc() == self.limit()
        {
            self.end_file_reading();
        }
        self.print_ln();
        self.term_in.discard_input();
    }
}
