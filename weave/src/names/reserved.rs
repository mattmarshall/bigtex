//! The table of reserved words.
//!
//! # Initializing the table of reserved words
//!
//! Part 7 of the book, §63 to §64.
//!
//! ## §63
//!
//! We have to get Pascal’s reserved words into the hash table, and the
//! simplest way to do this is to insert them every time `WEAVE` is run.
//! A few macros permit us to do the initialization with a compact program.
//!
//! ## §64
//!
//! The intended use of the macros above might not be immediately obvious,
//! but the riddle is answered by the following:

use crate::names::NamePointer;

/// The table of reserved words.
pub struct Reserved {
    /// Points to the identifier just inserted.
    ///
    /// §63
    pub cur_name: NamePointer,
}

impl Default for Reserved {
    fn default() -> Self {
        Reserved {
            cur_name: NamePointer(0),
        }
    }
}
