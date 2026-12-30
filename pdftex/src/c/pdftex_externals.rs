//! From `pdftex_externals`.
//!
//! What joins the translated pdfTeX to the translated C of TeX Live's pdfTeX.
//!
//! pdftex.web calls routines that TeX Live writes in C; engine/pdftex/external.ch
//! declares them, and the translated program has them as the trait `External`.
//! //rust/texlive_c has that C as Rust: pdfTeX's own files, and what they use of
//! libpng, zlib and libmd5. This file, written by hand, is the rest. It has what
//! TeX Live takes from its other libraries: the search for files (kpathsea), the
//! clock, the format file (texmfmp.c), and regular expressions (glibc), which are
//! in regex.rs. It lends the C the buffers and strings of TeX.

use crate::Tex;
use crate::config::{FONT_MAX, POOL_SIZE};
use crate::system::External;
use crate::system::search::{SearchPaths, input_names, is_explicit};
use crate::system::regex::Regex;
use crate::system::clock::{date, date_and_time, now, start_of_job};
use crate::strings::PoolPointer;
use crate::arith::half;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::{bytes, resized, take};

use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use std::io::{Read, Seek, SeekFrom};

/// What these routines and the C keep from one call to the next.
#[derive(Default)]
pub struct ExternalState {
    pub(crate) paths: SearchPaths,
    pub(crate) c: CState,
    /// When the job started, in seconds since 1970. It is the time of
    /// `\pdfcreationdate`, the same all through a job.
    pub(crate) start: Option<u64>,
    /// What `regcomp` made last. The C has one regular expression at a time.
    regex: Option<Result<Regex, String>>,
    pub(crate) kpse: Kpse,
    /// A global variable of pdftex.web, with which writettf.c counts.
    pub(crate) k: u8,
    /// The lines that name the program, for the PDF file.
    pub(crate) banner: Ptr<i8>,
    pub(crate) version_string: Ptr<i8>,
    pub(crate) kpathsea_version: Ptr<i8>,
    pub(crate) start_time: Ptr<i8>,
    /// Copies of what TeX has, for C that keeps a pointer. Each is good until
    /// the next one is made.
    string_copy: Ptr<i8>,
    name_copy: Ptr<u8>,
    buffer_copy: Ptr<u8>,
}

/// What kpathsea says about itself.
pub struct Kpse {
    pub(crate) invocation_name: Ptr<i8>,
    pub(crate) debug: u32,
}

impl Default for Kpse {
    fn default() -> Self {
        Kpse { invocation_name: c!(b"pdftex"), debug: 0 }
    }
}

/// The format file and the PDF file belong to TeX. The C has no use for them
/// but to hand them to the routines below, which know which one they are for.
pub(crate) const FMT_FILE: Ptr<GzFileS> = Ptr::null();
pub(crate) const PDF_FILE: Ptr<IoFile> = Ptr::null();

/// The C asks this before it reads a map file, which a format file cannot keep.
pub(crate) const INI_VERSION: bool = false;

/// The banner line of the program, without what TeX Live adds about itself.
const BANNER: &str = "This is pdfTeX, Version 3.141592653-2.6-1.40.29";

fn lossy(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}

/// Text in hexadecimal digits.
fn hexadecimal(text: &[u8]) -> String {
    text.iter().map(|c| format!("{c:02X}")).collect()
}

/// A time as PDF writes it, `D:YYYYMMDDHHMMSSZ`.
fn pdf_time(seconds: u64) -> String {
    let (year, month, day) = date(seconds);
    format!("D:{year:04}{month:02}{day:02}{:02}{:02}{:02}Z", seconds / 3600 % 24, seconds / 60 % 60, seconds % 60)
}

impl Tex {
    /// The characters of a string of the pool. With small sizes the generated
    /// code keeps string numbers in 16 bits.
    pub(crate) fn string(&self, s: impl Into<i32>) -> &[u8] {
        let s = s.into();
        // The TRIP program has smaller integers here.
        let start = |s: i32| i32::from(self.strings.str_start[s as usize]) as usize;
        &self.strings.str_pool[start(s)..start(s + 1)]
    }

    /// Whether the pool has room for `n` more characters and one to spare.
    /// When it has not, the pool is made full, and TeX reports that as soon
    /// as it asks for room itself.
    fn pool_has_room(&mut self, n: usize) -> bool {
        if self.strings.pool_ptr.index() + n >= POOL_SIZE as usize {
            self.strings.pool_ptr = PoolPointer(POOL_SIZE);
            return false;
        }
        true
    }

    /// Add some text to the string that is being made, if there is room.
    fn append_text(&mut self, text: &[u8]) {
        if self.pool_has_room(text.len()) {
            self.strings.str_pool[self.strings.pool_ptr.index()..][..text.len()].copy_from_slice(text);
            self.strings.pool_ptr += text.len() as i32;
        }
    }

    /// The file that a name given to `\pdffilesize` and the like stands for.
    /// TeX Live looks for it as it does for a TeX input file.
    fn input_file(&mut self, s: i32) -> Option<PathBuf> {
        let name = lossy(self.string(s));
        self.external.paths.find("TEXINPUTS", &input_names(name))
    }

    /// The buffer that is in use for the PDF file or for an object stream.
    pub(crate) fn pdf_buffer(&mut self) -> &mut Box<[u8]> {
        if self.pdf_output.pdf_buf == 0 { &mut self.pdf_output.pdf_op_buf } else { &mut self.pdf_output.pdf_os_buf }
    }

    /// What is in the buffer, for C that keeps a pointer to it until it has
    /// used it up.
    pub(crate) fn pdf_buffer_copy(&mut self) -> Ptr<u8> {
        self.external.c.memory.free(self.external.buffer_copy.cast());
        let used = self.pdf_output.pdf_ptr as usize;
        let text = self.pdf_buffer()[..used].to_vec();
        let copy = self.external.c.memory.malloc(text.len() as u64 + 1).cast();
        self.external.c.memory.bytes_mut(copy, text.len()).copy_from_slice(&text);
        self.external.buffer_copy = copy;
        copy
    }

    /// `name_of_file` as a C string.
    pub(crate) fn name_of_file_copy(&mut self) -> Ptr<u8> {
        self.external.c.memory.free(self.external.name_copy.cast());
        let name = self.files.name_of_file[..self.files.name_length as usize].to_vec();
        self.external.name_copy = self.external.c.memory.new_text(&name).cast();
        self.external.name_copy
    }

    /// A string of the pool as a C string, until the next one.
    pub(crate) fn makecstring(&mut self, s: impl Into<i32>) -> Ptr<i8> {
        let text = self.string(s).to_vec();
        self.keep_text(&text)
    }

    /// The same for the name of a file, without its quotes.
    fn makecfilename(&mut self, s: impl Into<i32>) -> Ptr<i8> {
        let mut text = self.string(s).to_vec();
        text.retain(|&c| c != b'"');
        self.keep_text(&text)
    }

    fn keep_text(&mut self, text: &[u8]) -> Ptr<i8> {
        self.external.c.memory.free(self.external.string_copy.cast());
        self.external.string_copy = self.external.c.memory.new_text(text);
        self.external.string_copy
    }

    /// Find a file of one of the kinds that kpathsea numbers. The variables
    /// are those of TeX Live's texmf.cnf.
    fn find_kind(&mut self, name: &str, kind: i32) -> Option<String> {
        let variable = match kind {
            11 => "TEXFONTMAPS",
            26 => "TEXINPUTS",
            32 => "T1FONTS",
            33 => "VFFONTS",
            36 => "TTFONTS",
            41 => "MISCFONTS",
            44 => "ENCFONTS",
            46 => "SFDFONTS",
            47 => "OPENTYPEFONTS",
            _ => panic!("there is no search path for files of kind {kind}"),
        };
        let names = if kind == 26 { input_names(name.to_owned()) } else { vec![name.to_owned()] };
        self.find_path(variable, &names)
    }

    /// The path to a file as kpathsea gives it, with `./` before that of one
    /// in the current directory.
    fn find_path(&mut self, variable: &'static str, names: &[String]) -> Option<String> {
        let path = self.external.paths.find(variable, names)?.to_string_lossy().into_owned();
        let is_local = names.contains(&path) && !is_explicit(&path);
        Some(if is_local { format!("./{path}") } else { path })
    }

    pub(crate) fn kpse_find_file(&mut self, name: Ptr<i8>, kind: i32, _must_exist: i32) -> Ptr<i8> {
        let name = lossy(self.external.c.memory.text(name));
        match self.find_kind(&name, kind) {
            Some(path) => self.external.c.memory.new_text(path.as_bytes()),
            None => Ptr::null(),
        }
    }

    pub(crate) fn kpse_find_glyph(&mut self, name: Ptr<i8>, dpi: u32, _format: i32, found: Ptr<KpseGlyphFileType>) -> Ptr<i8> {
        let text = lossy(self.external.c.memory.text(name));
        // The resolution itself first, and then those close to it.
        let near = (f64::from(dpi) / 500.0 + 1.0) as u32;
        let others = (1..=near).flat_map(|d| [dpi.wrapping_sub(d), dpi + d]);
        for dpi in std::iter::once(dpi).chain(others) {
            let Some(path) = self.find_path("PKFONTS", &[format!("{text}.{dpi}pk"), format!("dpi{dpi}/{text}.pk")]) else { continue };
            let copy = self.external.c.memory.xstrdup(name);
            self.external.c.memory.set(found.name(), copy);
            self.external.c.memory.set(found.dpi(), dpi);
            return self.external.c.memory.new_text(path.as_bytes());
        }
        Ptr::null()
    }

    /// Open the file that `name_of_file` stands for, and leave its path there.
    pub(crate) fn open_input(&mut self, file: Ptr<Ptr<IoFile>>, kind: i32, mode: Ptr<i8>) -> i32 {
        let name = lossy(&self.files.name_of_file[..self.files.name_length as usize]);
        let Some(path) = self.find_kind(&name, kind) else { return 0 };
        self.files.name_of_file.fill(b' ');
        self.files.name_of_file[..path.len()].copy_from_slice(path.as_bytes());
        self.files.name_length = path.len() as _;
        let name = self.external.c.memory.new_text(path.as_bytes());
        let opened = self.external.c.memory.fopen(name, mode);
        self.external.c.memory.free(name.cast());
        self.external.c.memory.set(file, opened);
        i32::from(!opened.is_null())
    }

    pub(crate) fn find_input_file(&mut self, s: i32) -> Ptr<i8> {
        let name = lossy(self.string(s));
        match self.find_path("TEXINPUTS", &input_names(name)) {
            Some(path) => self.external.c.memory.new_text(path.as_bytes()),
            None => Ptr::null(),
        }
    }

    /// TeX Live can list the files that a job reads.
    pub(crate) fn recorder_record_input(&mut self, _name: Ptr<i8>) {}

    /// Write bytes to the format file, four to a word.
    pub(crate) fn do_dump(&mut self, from: Ptr<i8>, size: i32, n: i32, _file: Ptr<GzFileS>) {
        let bytes = self.external.c.memory.bytes(from, (size * n) as usize).to_vec();
        for word in bytes.chunks(4) {
            let mut all = [0; 4];
            all[..word.len()].copy_from_slice(word);
            self.job.fmt_file.cur.set_int(i32::from_le_bytes(all));
            self.job.fmt_file.put();
        }
    }

    pub(crate) fn do_undump(&mut self, to: Ptr<i8>, size: i32, n: i32, _file: Ptr<GzFileS>) {
        let length = (size * n) as usize;
        for at in (0..length).step_by(4) {
            self.job.fmt_file.get();
            let word = self.job.fmt_file.cur.int().to_le_bytes();
            let part = (length - at).min(4);
            self.external.c.memory.bytes_mut(to.at(at as u64), part).copy_from_slice(&word[..part]);
        }
    }

    /// Fix the time of the job.
    pub(crate) fn initstarttime(&mut self) {
        if self.external.start.is_none() {
            let start = start_of_job();
            self.external.start = Some(start);
            self.external.start_time = self.external.c.memory.new_text(pdf_time(start).as_bytes());
        }
    }

    #[allow(non_snake_case)]
    pub(crate) fn convertStringToHexString(&mut self, from: Ptr<i8>, to: Ptr<i8>, n: i32) {
        let text = hexadecimal(self.external.c.memory.bytes(from, n as usize));
        self.external.c.memory.set_text(to, text.as_bytes());
    }

    pub(crate) fn removepdffile(&mut self) {
        if self.files.output_file_name != 0 && self.pdf_output.fixed_pdf_draftmode == 0 {
            self.pdf_output.pdf_file.close();
            let name = lossy(self.string(self.files.output_file_name));
            let _ = std::fs::remove_file(name);
        }
    }

    /// The number of the empty string, which is one of those that TeX starts
    /// with, after those of one character.
    pub(crate) fn getnullstr(&mut self) -> i32 {
        (256..).find(|&s| self.string(s).is_empty()).expect("an empty string")
    }

    /// `zround` of web2c.
    pub(crate) fn round(&mut self, x: f64) -> i32 {
        x.round().clamp(-2147483647.0, 2147483647.0) as i32
    }

    /// Leave at once, as the C does after an error.
    pub fn exit(&mut self, status: i32) -> ! {
        self.printer.log_file.close();
        self.printer.term_out.close();
        std::process::exit(status)
    }

    pub(crate) fn abort(&mut self) -> ! {
        self.exit(134)
    }

    /// The MD5 digest of some text, by the C.
    pub(crate) fn md5(&mut self, text: &[u8]) -> Vec<u8> {
        let frame = self.external.c.memory.enter();
        let state = self.external.c.memory.local::<Md5StateS>(1);
        let digest = self.external.c.memory.local::<u8>(16);
        let copy = self.external.c.memory.new_text(text);
        self.md5_init(state);
        self.md5_append(state, copy.cast(), text.len() as i32);
        self.md5_finish(state, digest);
        self.external.c.memory.free(copy.cast());
        let bytes = self.external.c.memory.bytes(digest, 16).to_vec();
        self.external.c.memory.leave(frame);
        bytes
    }

    // Routines of C libraries.

    /// The resolution of a font at a step of magnification, if `dpi` is only
    /// a rounding error away from one.
    pub(crate) fn kpse_magstep_fix(&mut self, dpi: u32, base: u32, _steps: Ptr<i32>) -> u32 {
        let magstep = |steps: i32| {
            let half = if steps % 2 == 1 { 1.095445115 } else { 1.0 };
            let t = (0..steps / 2).fold(half, |t, _| t * 1.2);
            let base = f64::from(base);
            (0.5 + if dpi < base as u32 { base / t } else { base * t }) as i32
        };
        (0..40).map(magstep).find(|step| (step - dpi as i32).abs() <= 1).map_or(dpi, |step| step as u32)
    }

    pub(crate) fn kpse_bitmap_tolerance(&mut self, dpi: f64, wanted: f64) -> i32 {
        let near = (wanted / 500.0 + 1.0) as u32;
        i32::from((wanted - f64::from(near)).max(0.0).trunc() <= dpi && dpi <= (wanted + f64::from(near)).trunc())
    }

    pub(crate) fn xfwrite(&mut self, from: Ptr<Void>, size: u64, n: u64, _file: Ptr<IoFile>) -> u64 {
        self.pdf_output.pdf_file.write_all(self.external.c.memory.bytes(from.cast::<u8>(), (size * n) as usize));
        n
    }

    pub(crate) fn xfflush(&mut self, _file: Ptr<IoFile>) -> i32 {
        0
    }

    /// libpng jumps back into writepng.c after an error, which ends the job.
    pub(crate) fn longjmp(&mut self, _place: Ptr<JmpBufTag>, _value: i32) {
        self.pdftex_fail(c!(b"libpng: internal error"), &[]);
    }

    pub(crate) fn regcomp(&mut self, _regex: Ptr<RegexT>, pattern: Ptr<i8>, flags: i32) -> i32 {
        let regex = Regex::new(self.external.c.memory.text(pattern), flags & 2 != 0);
        let failed = regex.is_err();
        self.external.regex = Some(regex.map_err(|message| message.to_string()));
        failed.into()
    }

    pub(crate) fn regerror(&mut self, _code: i32, _regex: Ptr<RegexT>, to: Ptr<i8>, n: u64) -> u64 {
        let Some(Err(message)) = &self.external.regex else { panic!("regerror without an error") };
        let message = message.clone();
        if n > 0 {
            self.external.c.memory.set_text(to, message.as_bytes());
        }
        message.len() as u64 + 1
    }

    pub(crate) fn regexec(&mut self, _regex: Ptr<RegexT>, text: Ptr<i8>, n: u64, to: Ptr<RegmatchT>, _flags: i32) -> i32 {
        let Some(Ok(regex)) = &self.external.regex else { panic!("regcomp comes first") };
        let Some(groups) = regex.find(self.external.c.memory.text(text), n as usize) else { return 1 };
        for i in 0..n {
            let (from, to_) = groups.get(i as usize).copied().flatten().map_or((-1, -1), |(a, b)| (a as i32, b as i32));
            self.external.c.memory.set(to.at(i).rm_so(), from);
            self.external.c.memory.set(to.at(i).rm_eo(), to_);
        }
        0
    }

    pub(crate) fn regfree(&mut self, _regex: Ptr<RegexT>) {
        self.external.regex = None;
    }

    // xpdf looks here for a home directory if HOME is not set, and does
    // without one if nobody is there.

    pub(crate) fn getuid(&mut self) -> u32 {
        0
    }

    pub(crate) fn getpwuid(&mut self, _user: u32) -> Ptr<Passwd> {
        Ptr::null()
    }

    pub(crate) fn getpwnam(&mut self, _name: Ptr<i8>) -> Ptr<Passwd> {
        Ptr::null()
    }
}

impl External for Tex {
    /// Something that is not here was asked for.
    fn missing(&mut self, what: &str) -> ! {
        let what = self.keep_text(what.as_bytes());
        self.pdftex_fail(c!(b"%s is not built into this pdfTeX"), &[what.into()]);
        unreachable!("pdftex_fail does not return")
    }

    fn find_input(&mut self) -> bool {
        self.find("TEXINPUTS", input_names)
    }

    fn find_font(&mut self) -> bool {
        let is_virtual = self.files.name_of_file[..self.files.name_length as usize].ends_with(b".vf");
        self.find(if is_virtual { "VFFONTS" } else { "TEXFONTS" }, |name| vec![name])
    }

    fn find_format(&mut self) -> bool {
        self.find("TEXFORMATS", |name| vec![name])
    }

    fn date_and_time(&mut self, t: &mut i32, d: &mut i32, m: &mut i32, y: &mut i32) {
        (*t, *d, *m, *y) = date_and_time();
    }

    fn init_start_time(&mut self) {
        self.initstarttime();
    }

    /// The clock, for `\pdfelapsedtime` and for the first random numbers.
    fn seconds_and_micros(&mut self, s: &mut i32, m: &mut i32) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        *s = now.as_secs() as i32;
        *m = now.subsec_micros() as i32;
    }

    fn pdfassert(&mut self, b: bool) {
        assert!(b);
    }

    fn getcreationdate(&mut self) {
        self.initstarttime();
        let text = pdf_time(self.external.start.unwrap_or(0));
        self.append_text(text.as_bytes());
    }

    /// The time when a file was last changed, or nothing if there is no such
    /// file.
    fn getfilemoddate(&mut self, s: i32) {
        let changed = self.input_file(s).and_then(|p| p.metadata().ok()).and_then(|m| m.modified().ok());
        if let Some(seconds) = changed.and_then(|t| t.duration_since(UNIX_EPOCH).ok()) {
            self.append_text(pdf_time(seconds.as_secs()).as_bytes());
        }
    }

    /// The length of a file in bytes, or nothing.
    fn getfilesize(&mut self, s: i32) {
        if let Some(data) = self.input_file(s).and_then(|p| p.metadata().ok()) {
            self.append_text(data.len().to_string().as_bytes());
        }
    }

    /// `len` bytes of a file from byte `pos`, in hexadecimal digits.
    fn getfiledump(&mut self, s: i32, pos: i32, len: i32) {
        if len == 0 || !self.pool_has_room(2 * len as usize + 1) {
            return;
        }
        let mut data = Vec::new();
        let read = self.input_file(s).and_then(|p| std::fs::File::open(p).ok()).and_then(|mut f| {
            f.seek(SeekFrom::Start(pos as u64)).ok()?;
            f.take(len as u64).read_to_end(&mut data).ok()
        });
        if read.is_some() {
            self.append_text(hexadecimal(&data).as_bytes());
        }
    }

    /// The MD5 digest of a string, or of the file that it names, in
    /// hexadecimal digits.
    fn getmd5sum(&mut self, s: i32, is_file: bool) {
        let text = if is_file {
            let Some(data) = self.input_file(s).and_then(|p| std::fs::read(p).ok()) else { return };
            data
        } else {
            self.string(s).to_vec()
        };
        let digest = self.md5(&text);
        self.append_text(hexadecimal(&digest).as_bytes());
    }

    /// Write the buffer from `a` to `b` to the PDF file.
    fn write_pdf(&mut self, a: i32, b: i32) {
        let buffer = if self.pdf_output.pdf_buf == 0 { &self.pdf_output.pdf_op_buf } else { &self.pdf_output.pdf_os_buf };
        self.pdf_output.pdf_file.write_all(&buffer[a as usize..=b as usize]);
    }

    /// Fill in the length of a stream in the dictionary before it.
    fn write_stream_length(&mut self, len: i32, at: i32) {
        if self.pdf_output.fixed_pdf_draftmode == 0 {
            self.pdf_output.pdf_file.write_at(at as u64, len.to_string().as_bytes());
        }
    }

    /// Make room for one more font inside a virtual font.
    fn allocvffnts(&mut self) {
        let n = self.pdf_fonts.vf_nf.index() + 1;
        if n > self.pdf_fonts.vf_e_fnts.len() {
            self.pdf_fonts.vf_e_fnts = resized(take(&mut self.pdf_fonts.vf_e_fnts), n + FONT_MAX as usize);
            self.pdf_fonts.vf_i_fnts = resized(take(&mut self.pdf_fonts.vf_i_fnts), n + FONT_MAX as usize);
        }
    }

    fn remove_pdffile(&mut self) {
        self.removepdffile();
    }

    /// Called when the job begins. Note which font map file to read when the
    /// first font is needed, and make the string for `\pdftexbanner`.
    fn pdf_init_map_file(&mut self) {
        self.external.banner = self.external.c.memory.new_text(BANNER.as_bytes());
        self.external.version_string = c!(b" (bigtex)");
        self.external.kpathsea_version = c!(b"translated to Rust");
        self.makepdftexbanner();
        self.pdfinitmapfile(c!(b"pdftex.map"));
    }

    // All others are in C.
    c_externals!();
}
