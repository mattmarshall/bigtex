//! zlib.

use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

pub mod adler32;
pub mod crc32;
pub mod deflate;
pub mod inffast;
pub mod inflate;
pub mod inftrees;
pub mod trees;
pub mod zutil;
