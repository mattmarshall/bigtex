//! Phase one: the cross references.
//!
//! Methods of [`Weave`]:
//!
//! - [`pascal_xref`](crate::Weave::pascal_xref): Makes cross references for Pascal identifiers.
//! - [`outer_xref`](crate::Weave::outer_xref): Extension of `Pascal_xref`.
//! - [`mod_check`](crate::Weave::mod_check): Print anomalies in subtree `p`.
//!
//! # Phase one processing
//!
//! Part 11 of the book, §108 to §120.
//!
//! ## §108
//!
//! We now have accumulated enough subroutines to make it possible to carry out
//! `WEAVE`’s first pass over the source file. If everything works right,
//! both phase one and phase two of `WEAVE` will assign the same numbers to
//! modules, and these numbers will agree with what `TANGLE` does.
//!
//! The global variable [`next_control`] often contains the most recent output of
//! [`get_next`]; in interesting cases, this will be the control code that
//! ended a module or part of a module.
//!
//! ## §109
//!
//! The overall processing strategy in phase one has the following
//! straightforward outline.
//!
//! ## §113
//!
//! In the TeX part of a module, cross reference entries are made only for
//! the identifiers in Pascal texts enclosed in `|…|`, or for control texts
//! enclosed in `@^``…``@>` or `@.``…``@>`
//! or `@:``…``@>`.
//!
//! ## §114
//!
//! During the definition and Pascal parts of a module, cross references
//! are made for all identifiers except reserved words; however, the
//! identifiers in a format definition are referenced even if they are
//! reserved. The TeX code in comments is, of course, ignored, except for
//! Pascal portions enclosed in `|…|`; the text of a module name is skipped
//! entirely, even if it contains `|…|` constructions.
//!
//! The variables [`lhs`] and [`rhs`] point to the respective identifiers involved
//! in a format definition.
//!
//! ## §115
//!
//! When we get to the following code we have `next_control>=format`.
//!
//! ## §116
//!
//! Error messages for improper format definitions will be issued in phase
//! two. Our job in phase one is to define the [`ilk`] of a properly formatted
//! identifier, and to fool the [`new_xref`] routine into thinking that the
//! identifier on the right-hand side of the format definition is not a
//! reserved word.
//!
//! ## §117
//!
//! Finally, when the TeX and definition parts have been treated, we have
//! `next_control>=begin_Pascal`.
//!
//! ## §118
//!
//! After phase one has looked at everything, we want to check that each
//! module name was both defined and used.
//! The variable [`cur_xref`] will point to cross references for the
//! current module name of interest.
//!
//! [`cur_xref`]: field@crate::phases::one::PhaseOne::cur_xref
//! [`get_next`]: crate::Weave::get_next
//! [`ilk`]: field@crate::names::Names::ilk
//! [`lhs`]: field@crate::phases::one::PhaseOne::lhs
//! [`new_xref`]: crate::Weave::new_xref
//! [`next_control`]: field@crate::phases::one::PhaseOne::next_control
//! [`rhs`]: field@crate::phases::one::PhaseOne::rhs

use crate::Weave;
use crate::config::{HARMLESS_MESSAGE, SPOTLESS};
use crate::names::{DEF_FLAG, NamePointer, PROC_LIKE, VAR_LIKE, XrefNumber};
use crate::input::{FORMAT, XREF_TYPEWRITER};
use crate::input::lexer::IDENTIFIER;
use crate::parser::scraps::Exit;
use pascal_rt::code;

/// Control code waiting to be acting upon.
///
/// §108
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NextControl(pub i32);

code!(NextControl);

/// Phase one: the cross references.
pub struct PhaseOne {
    /// Control code waiting to be acting upon.
    ///
    /// §108
    pub next_control: NextControl,
    /// Indices into [`byte_start`] for format identifiers.
    ///
    /// §114
    ///
    /// [`byte_start`]: field@crate::names::Names::byte_start
    pub lhs: NamePointer,
    /// Indices into [`byte_start`] for format identifiers.
    ///
    /// §114
    ///
    /// [`byte_start`]: field@crate::names::Names::byte_start
    pub rhs: NamePointer,
    /// Temporary cross reference pointer.
    ///
    /// §118
    pub cur_xref: XrefNumber,
}

impl Default for PhaseOne {
    fn default() -> Self {
        PhaseOne {
            next_control: NextControl(0),
            lhs: NamePointer(0),
            rhs: NamePointer(0),
            cur_xref: XrefNumber(0),
        }
    }
}

/// # Phase one: the cross references
///
/// See [`phases::one`](crate::phases::one).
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
    pub fn pascal_xref(&mut self) -> Result<(), Exit> {
        let mut p: NamePointer = NamePointer(0);
        while self.phase_one.next_control < FORMAT {
            if self.phase_one.next_control >= IDENTIFIER
                && self.phase_one.next_control <= XREF_TYPEWRITER
            {
                p = self.id_lookup(self.phase_one.next_control.0 - IDENTIFIER.0)?;
                self.new_xref(p)?;
                if self.names.ilk[p.index()] as i32 == PROC_LIKE
                    || self.names.ilk[p.index()] as i32 == VAR_LIKE
                {
                    self.names.xref_switch = DEF_FLAG;
                }
            }
            self.phase_one.next_control = self.get_next()?;
            if self.phase_one.next_control == 124 || self.phase_one.next_control == 123 {
                return Ok(());
            }
        }
        Ok(())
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
    pub fn outer_xref(&mut self) -> Result<(), Exit> {
        let mut bal: i32 = 0;
        while self.phase_one.next_control < FORMAT {
            if self.phase_one.next_control != 123 {
                self.pascal_xref()?;
            } else {
                bal = self.skip_comment(1);
                self.phase_one.next_control = NextControl(124);
                while bal > 0 {
                    self.pascal_xref()?;
                    if self.phase_one.next_control == 124 {
                        bal = self.skip_comment(bal);
                    } else {
                        bal = 0;
                    };
                }
            };
        }
        Ok(())
    }

    /// Print anomalies in subtree `p`.
    ///
    /// The following recursive procedure
    /// walks through the tree of module names and prints out anomalies.
    ///
    /// §119
    pub fn mod_check(&mut self, mut p: NamePointer) {
        if p > 0 {
            self.mod_check(NamePointer(self.names.link[p.index()] as i32));
            self.phase_one.cur_xref = XrefNumber(self.names.xref[p.index()] as i32);
            if self.names.num(self.phase_one.cur_xref) < DEF_FLAG {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Never defined: <");
                self.names.print_id(p, &mut self.chars, &mut self.files);
                self.files.term_out.write_char(b'>');
                if self.errors.history == SPOTLESS {
                    self.errors.history = HARMLESS_MESSAGE;
                }
            }
            while self.names.num(self.phase_one.cur_xref) >= DEF_FLAG {
                self.phase_one.cur_xref = self.names.xlink(self.phase_one.cur_xref);
            }
            if self.phase_one.cur_xref == 0 {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Never used: <");
                self.names.print_id(p, &mut self.chars, &mut self.files);
                self.files.term_out.write_char(b'>');
                if self.errors.history == SPOTLESS {
                    self.errors.history = HARMLESS_MESSAGE;
                }
            }
            self.mod_check(NamePointer(self.names.ilk[p.index()] as i32));
        }
    }
}
