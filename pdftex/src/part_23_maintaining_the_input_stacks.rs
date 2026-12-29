//! Part 23: Maintaining the input stacks
//!
//! # §349
//!
//! The following subroutines change the input status in commonly needed ways.
//!
//! First comes `push_input`, which stores the current state and creates a
//! new level (having, initially, the same properties as the old).
//!
//! # §350
//!
//! And of course what goes up must come down.
//!
//! # §359
//!
//! To get TeX’s whole input mechanism going, we perform the following
//! actions.
use super::*;
impl Tex {
    /// Here is a procedure that starts a new level of token-list input, given
    /// a token list `p` and its type `t`. If `t=macro`, the calling routine should
    /// set `name` and `loc`.
    ///
    /// §351
    pub fn begin_token_list(&mut self, mut p: i32, mut t: i32) {
        if self.input_ptr > self.max_in_stack {
            self.max_in_stack = self.input_ptr;
            if self.input_ptr == STACK_SIZE {
                self.overflow(669, STACK_SIZE);
            }
        }
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.input_ptr += 1;
        self.set_state(TOKEN_LIST);
        self.set_start(p);
        self.set_token_type(t);
        if t >= MACRO {
            self.set_token_ref_count(p, self.token_ref_count(p) + 1);
            if t == MACRO {
                self.set_param_start(self.param_ptr);
            } else {
                self.set_loc(self.link(p));
                if self.tracing_macros() > 1 {
                    self.begin_diagnostic();
                    self.print_nl(347);
                    match t {
                        MARK_TEXT => {
                            self.print_esc(362);
                        }
                        WRITE_TEXT => {
                            self.print_esc(670);
                        }
                        _ => {
                            self.print_cmd_chr(ASSIGN_TOKS, t + 627153);
                        }
                    };
                    self.print(630);
                    self.token_show(p);
                    self.end_diagnostic(false);
                }
            };
        } else {
            self.set_loc(p);
        };
    }
    /// Leave a token-list input level.
    ///
    /// When a token list has been fully scanned, the following computations
    /// should be done as we leave that level of input. The `token_type` tends
    /// to be equal to either `backed_up` or `inserted` about 2/3 of the time.
    ///
    /// §352
    pub fn end_token_list(&mut self) {
        if self.token_type() >= BACKED_UP {
            if self.token_type() <= INSERTED {
                self.flush_list(self.start());
            } else {
                self.delete_token_ref(self.start());
                if self.token_type() == MACRO {
                    while self.param_ptr > self.param_start() {
                        self.param_ptr -= 1;
                        self.flush_list(self.param_stack[self.param_ptr as usize]);
                    }
                }
            };
        } else if self.token_type() == U_TEMPLATE {
            if self.align_state > 500000 {
                self.align_state = 0;
            } else {
                self.fatal_error(671);
            };
        }
        self.input_ptr -= 1;
        self.cur_input = self.input_stack[self.input_ptr as usize];
        if self.interrupt != 0 {
            self.pause_for_instructions();
        }
    }
    /// Undoes one token of input.
    ///
    /// Sometimes TeX has read too far and wants to “unscan” what it has
    /// seen. The `back_input` procedure takes care of this by putting the token
    /// just scanned back into the input stream, ready to be read again. This
    /// procedure can be used only if `cur_tok` represents the token to be
    /// replaced. Some applications of TeX use this procedure a lot,
    /// so it has been slightly optimized for speed.
    ///
    /// §353
    pub fn back_input(&mut self) {
        let mut p: i32 = 0;
        while self.state() == TOKEN_LIST && self.loc() == 0
            && self.token_type() != V_TEMPLATE
        {
            self.end_token_list();
        }
        p = self.get_avail();
        self.set_info(p, self.cur_tok);
        if self.cur_tok < RIGHT_BRACE_LIMIT {
            if self.cur_tok < LEFT_BRACE_LIMIT {
                self.align_state -= 1;
            } else {
                self.align_state += 1;
            };
        }
        if self.input_ptr > self.max_in_stack {
            self.max_in_stack = self.input_ptr;
            if self.input_ptr == STACK_SIZE {
                self.overflow(669, STACK_SIZE);
            }
        }
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.input_ptr += 1;
        self.set_state(TOKEN_LIST);
        self.set_start(p);
        self.set_token_type(BACKED_UP);
        self.set_loc(p);
    }
    /// Back up one token and call `error`.
    ///
    /// The `back_error` routine is used when we want to replace an offending token
    /// just before issuing an error message. This routine, like `back_input`,
    /// requires that `cur_tok` has been set. We disable interrupts during the
    /// call of `back_input` so that the help message won’t be lost.
    ///
    /// §355
    pub fn back_error(&mut self) {
        self.ok_to_interrupt = false;
        self.back_input();
        self.ok_to_interrupt = true;
        self.error();
    }
    /// Back up one inserted token and call `error`.
    ///
    /// §355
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
    /// §356
    pub fn begin_file_reading(&mut self) {
        if self.in_open == MAX_IN_OPEN {
            self.overflow(672, MAX_IN_OPEN);
        }
        if self.first == BUF_SIZE {
            self.overflow(258, BUF_SIZE);
        }
        self.in_open += 1;
        if self.input_ptr > self.max_in_stack {
            self.max_in_stack = self.input_ptr;
            if self.input_ptr == STACK_SIZE {
                self.overflow(669, STACK_SIZE);
            }
        }
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.input_ptr += 1;
        self.set_index(self.in_open);
        self.eof_seen[(self.index() - 1) as usize] = false;
        self.grp_stack[self.index() as usize] = self.cur_boundary;
        self.if_stack[self.index() as usize] = self.cond_ptr;
        self.line_stack[(self.index() - 1) as usize] = self.line;
        self.set_start(self.first);
        self.set_state(MID_LINE);
        self.set_name(0);
    }
    /// Conversely, the variables must be downdated when such a level of input
    /// is finished:
    ///
    /// §357
    pub fn end_file_reading(&mut self) {
        self.first = self.start();
        self.line = self.line_stack[(self.index() - 1) as usize];
        if self.name() == 18 || self.name() == 19 {
            self.pseudo_close();
        } else if self.name() > 17 {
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
    /// inserted ‘`\show`’ commands, the following routine removes completed
    /// error-inserted lines from memory.
    ///
    /// §358
    pub fn clear_for_error_prompt(&mut self) {
        while self.state() != TOKEN_LIST && self.terminal_input()
            && self.input_ptr > 0 && self.loc() > self.limit()
        {
            self.end_file_reading();
        }
        self.print_ln();
        self.term_in.discard_input();
    }
}
