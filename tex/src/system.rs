//! What TeX asks of the system: files, search paths and the clock.
//!
//! The routines that names.ch declares [`external`], for the programs that have
//! no others.
//!
//! [`external`]: crate::system::External

use crate::Tex;
use crate::system::search::{SearchPaths, input_names};
use crate::system::clock::date_and_time;

pub mod search;
pub mod clock;

/// What these routines keep from one call to the next.
#[derive(Default)]
pub struct ExternalState {
    pub(crate) paths: SearchPaths,
}

impl External for Tex {
    fn missing(&mut self, routine: &str) -> ! {
        unreachable!("{routine} is not written")
    }

    fn find_input(&mut self) -> bool {
        self.find("TEXINPUTS", input_names)
    }

    fn find_font(&mut self) -> bool {
        self.find("TEXFONTS", |name| vec![name])
    }

    fn find_format(&mut self) -> bool {
        self.find("TEXFORMATS", |name| vec![name])
    }

    fn date_and_time(&mut self, t: &mut i32, d: &mut i32, m: &mut i32, y: &mut i32) {
        (*t, *d, *m, *y) = date_and_time();
    }
}

pub trait External {
    fn missing(&mut self, routine: &str) -> !;
    fn find_input(&mut self) -> bool {
        self.missing("find_input")
    }

    fn find_font(&mut self) -> bool {
        self.missing("find_font")
    }

    fn find_format(&mut self) -> bool {
        self.missing("find_format")
    }

    fn date_and_time(&mut self, t: &mut i32, d: &mut i32, m: &mut i32, y: &mut i32) {
        self.missing("date_and_time")
    }
}
