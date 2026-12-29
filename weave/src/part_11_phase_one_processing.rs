//! Part 11: Phase one processing
//!
//! # §108
//!
//! We now have accumulated enough subroutines to make it possible to carry out
//! `WEAVE`’s first pass over the source file. If everything works right,
//! both phase one and phase two of `WEAVE` will assign the same numbers to
//! modules, and these numbers will agree with what `TANGLE` does.
//!
//! The global variable `next_control` often contains the most recent output of
//! `get_next`; in interesting cases, this will be the control code that
//! ended a module or part of a module.
//!
//! # §109
//!
//! The overall processing strategy in phase one has the following
//! straightforward outline.
//!
//! # §113
//!
//! In the TeX part of a module, cross reference entries are made only for
//! the identifiers in Pascal texts enclosed in `|…|`, or for control texts
//! enclosed in `@^``…``@>` or `@.``…``@>`
//! or `@:``…``@>`.
//!
//! # §114
//!
//! During the definition and Pascal parts of a module, cross references
//! are made for all identifiers except reserved words; however, the
//! identifiers in a format definition are referenced even if they are
//! reserved. The TeX code in comments is, of course, ignored, except for
//! Pascal portions enclosed in `|…|`; the text of a module name is skipped
//! entirely, even if it contains `|…|` constructions.
//!
//! The variables `lhs` and `rhs` point to the respective identifiers involved
//! in a format definition.
//!
//! # §115
//!
//! When we get to the following code we have `next_control>=format`.
//!
//! # §116
//!
//! Error messages for improper format definitions will be issued in phase
//! two. Our job in phase one is to define the `ilk` of a properly formatted
//! identifier, and to fool the `new_xref` routine into thinking that the
//! identifier on the right-hand side of the format definition is not a
//! reserved word.
//!
//! # §117
//!
//! Finally, when the TeX and definition parts have been treated, we have
//! `next_control>=begin_Pascal`.
//!
//! # §118
//!
//! After phase one has looked at everything, we want to check that each
//! module name was both defined and used.
//! The variable `cur_xref` will point to cross references for the
//! current module name of interest.
use super::*;
impl Weave {
    /// Makes cross references for Pascal identifiers.
    ///
    /// ~~~text
    /// The |Pascal_xref| subroutine stores references to identifiers in
    /// \PASCAL\ text material beginning with the current value of |next_control|
    /// and continuing until |next_control| is `\.\{' or `\v', or until the next
    /// ``milestone'' is passed (i.e., |next_control>=format|). If
    /// |next_control>=format| when |Pascal_xref| is called, nothing will happen;
    /// but if |next_control="|"| upon entry, the procedure assumes that this is
    /// the `\v' preceding \PASCAL\ text that is to be processed.
    /// ~~~
    ///
    /// The program uses the fact that our internal code numbers satisfy
    /// the relations `xref_roman=identifier+roman` and `xref_wildcard=identifier +wildcard` and `xref_typewriter=identifier+ typewriter` and `normal=0`. An implied ‘`@!`’ is inserted after
    /// `function`, `procedure`, `program`, and `var`.
    ///
    /// §111
    pub fn pascal_xref(&mut self) {
        let mut p: i32 = 0;
        while self.next_control < FORMAT {
            if self.next_control >= IDENTIFIER
                && self.next_control <= XREF_TYPEWRITER
            {
                p = self.id_lookup(self.next_control - IDENTIFIER);
                self.new_xref(p);
                if self.ilk[p as usize] as i32 == PROC_LIKE
                    || self.ilk[p as usize] as i32 == VAR_LIKE
                {
                    self.xref_switch = DEF_FLAG;
                }
            }
            self.next_control = self.get_next();
            if self.next_control == 124 || self.next_control == 123 {
                return;
            }
        }
    }
    /// Extension of `Pascal_xref`.
    ///
    /// ~~~text
    /// The |outer_xref| subroutine is like |Pascal_xref| but it begins
    /// with |next_control<>"|"| and ends with |next_control>=format|. Thus, it
    /// handles \PASCAL\ text with embedded comments.
    /// ~~~
    ///
    /// §112
    pub fn outer_xref(&mut self) {
        let mut bal: i32 = 0;
        while self.next_control < FORMAT {
            if self.next_control != 123 {
                self.pascal_xref();
            } else {
                bal = self.skip_comment(1);
                self.next_control = 124;
                while bal > 0 {
                    self.pascal_xref();
                    if self.next_control == 124 {
                        bal = self.skip_comment(bal);
                    } else {
                        bal = 0;
                    };
                }
            };
        }
    }
    /// Print anomalies in subtree `p`.
    ///
    /// The following recursive procedure
    /// walks through the tree of module names and prints out anomalies.
    ///
    /// §119
    pub fn mod_check(&mut self, mut p: i32) {
        if p > 0 {
            self.mod_check(self.link[p as usize] as i32);
            self.cur_xref = self.xref[p as usize] as i32;
            if self.num(self.cur_xref) < DEF_FLAG {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Never defined: <");
                self.print_id(p);
                self.term_out.write_char(b'>');
                if self.history == SPOTLESS {
                    self.history = HARMLESS_MESSAGE;
                }
            }
            while self.num(self.cur_xref) >= DEF_FLAG {
                self.cur_xref = self.xlink(self.cur_xref);
            }
            if self.cur_xref == 0 {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Never used: <");
                self.print_id(p);
                self.term_out.write_char(b'>');
                if self.history == SPOTLESS {
                    self.history = HARMLESS_MESSAGE;
                }
            }
            self.mod_check(self.ilk[p as usize] as i32);
        }
    }
}
