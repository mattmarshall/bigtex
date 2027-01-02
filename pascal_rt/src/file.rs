//! Pascal files. `cur` is the file variable, `f^` in Pascal.
//!
//! A program that opens a file without naming it, or by a name that means
//! something only on the machine it was written for, can be given one with
//! `bind` or `bind_bytes`.

use std::mem::size_of;
use std::borrow::Cow;
use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::Zero;

/// An element of a file, with a fixed size.
pub trait Item: Zero {
    fn size() -> usize;
    fn load(b: &[u8]) -> Self;
    fn save(&self, b: &mut [u8]);
}

macro_rules! items {
    ($($t:ty),*) => { $(impl Item for $t {
        #[inline]
        fn size() -> usize { size_of::<$t>() }
        #[inline]
        fn load(b: &[u8]) -> Self { <$t>::from_le_bytes(b.try_into().expect("item size")) }
        #[inline]
        fn save(&self, b: &mut [u8]) { b.copy_from_slice(&self.to_le_bytes()) }
    })* };
}
items!(u8, u16, i16, i32, f32, f64);

enum Binding {
    Path(PathBuf),
    Bytes(Cow<'static, [u8]>),
    Terminal,
    Errors,
}

#[derive(Default)]
enum Channel {
    #[default]
    Closed,
    /// A file being read, all of it in memory.
    Input { data: Cow<'static, [u8]>, pos: usize },
    /// Standard input, read one byte at a time so that prompts work.
    Keyboard,
    Output(BufWriter<File>),
    Screen(Box<dyn Write>),
}

/// Where a file may be. A name such as `TeXinputs:plain.tex` is looked up in
/// the directories of the environment variable `TEXINPUTS`, or in the current
/// directory. The WEB programs come from a system where the case of a file name
/// does not matter, so the name in lower case is tried as well.
fn candidates(name: &str) -> Vec<PathBuf> {
    let (dirs, name) = match name.split_once(':') {
        Some((area, rest)) => (std::env::var_os(area.to_uppercase()), rest),
        None => (None, name),
    };
    let dirs: Vec<PathBuf> = match dirs {
        Some(dirs) => std::env::split_paths(&dirs).collect(),
        None => vec![PathBuf::new()],
    };
    let names = [name.to_owned(), name.to_lowercase()];
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).collect()
}

#[derive(Default)]
struct Stream {
    channel: Channel,
    binding: Option<Binding>,
    failed: bool,
}

impl Stream {
    fn is_terminal(&self, name: &[u8]) -> bool {
        match self.binding {
            Some(Binding::Terminal) => true,
            Some(_) => false,
            None => name.trim_ascii_end().eq_ignore_ascii_case(b"TTY:"),
        }
    }

    fn open_input(&mut self, name: &[u8]) {
        self.close();
        let data = match &self.binding {
            Some(Binding::Bytes(b)) => Some(b.clone()),
            Some(Binding::Path(p)) => std::fs::read(p).ok().map(Cow::from),
            _ if self.is_terminal(name) => {
                self.channel = Channel::Keyboard;
                return;
            }
            _ => candidates(&String::from_utf8_lossy(name.trim_ascii_end()))
                .iter()
                .find_map(|p| std::fs::read(p).ok())
                .map(Cow::from),
        };
        match data {
            Some(data) => self.channel = Channel::Input { data, pos: 0 },
            None => self.failed = true,
        }
    }

    fn open_output(&mut self, name: &[u8]) {
        self.close();
        let path = match &self.binding {
            Some(Binding::Path(p)) => p.clone(),
            Some(Binding::Errors) => {
                self.channel = Channel::Screen(Box::new(io::stderr()));
                return;
            }
            _ if self.is_terminal(name) => {
                self.channel = Channel::Screen(Box::new(io::stdout()));
                return;
            }
            _ => {
                let name = String::from_utf8_lossy(name.trim_ascii_end()).into_owned();
                match name.split_once(':') {
                    Some((_, rest)) => rest.into(),
                    None => name.into(),
                }
            }
        };
        match File::create(path) {
            Ok(f) => self.channel = Channel::Output(BufWriter::new(f)),
            Err(_) => self.failed = true,
        }
    }

    fn close(&mut self) {
        self.flush();
        self.channel = Channel::Closed;
        self.failed = false;
    }

    /// Fill `b`, or return false at the end of the file.
    fn read(&mut self, b: &mut [u8]) -> bool {
        match &mut self.channel {
            Channel::Input { data, pos } => match data.get(*pos..*pos + b.len()) {
                Some(next) => {
                    b.copy_from_slice(next);
                    *pos += b.len();
                    true
                }
                None => false,
            },
            Channel::Keyboard => io::stdin().lock().read_exact(b).is_ok(),
            _ => panic!("reading a file that is not open for input"),
        }
    }

    fn write(&mut self, b: &[u8]) {
        let result = match &mut self.channel {
            Channel::Output(f) => f.write_all(b),
            Channel::Screen(f) => f.write_all(b),
            _ => panic!("writing a file that is not open for output"),
        };
        result.expect("write");
    }

    fn flush(&mut self) {
        match &mut self.channel {
            Channel::Output(f) => f.flush().expect("write"),
            Channel::Screen(f) => f.flush().expect("write"),
            _ => {}
        }
    }
}

macro_rules! common {
    () => {
        /// Use the file at `path` whatever name the program opens.
        pub fn bind(&mut self, path: impl AsRef<Path>) {
            self.stream.binding = Some(Binding::Path(path.as_ref().into()));
        }
        /// Read `data` whatever name the program opens.
        pub fn bind_bytes(&mut self, data: impl Into<Cow<'static, [u8]>>) {
            self.stream.binding = Some(Binding::Bytes(data.into()));
        }
        /// Use standard input or output whatever name the program opens.
        pub fn bind_terminal(&mut self) {
            self.stream.binding = Some(Binding::Terminal);
        }
        /// Write to standard error whatever name the program opens.
        pub fn bind_errors(&mut self) {
            self.stream.binding = Some(Binding::Errors);
        }
        pub fn rewrite(&mut self, name: &[u8]) {
            self.stream.open_output(name);
            self.eof = true;
        }
        pub fn eof(&self) -> bool {
            self.eof
        }
        /// Zero if the last `reset` or `rewrite` succeeded.
        pub fn erstat(&self) -> i32 {
            self.stream.failed.into()
        }
        pub fn close(&mut self) {
            self.stream.close();
        }
        pub fn flush(&mut self) {
            self.stream.flush();
        }
    };
}

/// `packed file of T`
#[derive(Default)]
pub struct PascalFile<T> {
    pub cur: T,
    eof: bool,
    stream: Stream,
}

impl<T: Item> Zero for PascalFile<T> {
    fn zero() -> Self {
        PascalFile { cur: T::zero(), eof: true, stream: Stream::default() }
    }
}

impl<T: Item> PascalFile<T> {
    common!();

    pub fn reset(&mut self, name: &[u8], _interactive: bool) {
        self.stream.open_input(name);
        self.eof = self.stream.failed;
        if !self.eof {
            self.get();
        }
    }

    pub fn get(&mut self) {
        let mut b = vec![0; T::size()];
        self.eof = !self.stream.read(&mut b);
        if !self.eof {
            self.cur = T::load(&b);
        }
    }

    pub fn put(&mut self) {
        let mut b = vec![0; T::size()];
        self.cur.save(&mut b);
        self.stream.write(&b);
    }

    pub fn write_item(&mut self, v: T) {
        self.cur = v;
        self.put();
    }

    /// The index of the element in `cur`, or the length at the end.
    pub fn cur_pos(&self) -> i32 {
        match &self.stream.channel {
            Channel::Input { pos, .. } => (pos / T::size()) as i32 - i32::from(!self.eof),
            _ => 0,
        }
    }

    /// Move to an element. A negative index means the end of the file.
    pub fn set_pos(&mut self, n: i32) {
        if let Channel::Input { data, pos } = &mut self.stream.channel {
            let len = data.len() / T::size();
            *pos = usize::try_from(n).map_or(len, |n| n.min(len)) * T::size();
        }
        self.get();
    }
}

impl PascalFile<u8> {
    /// Write some bytes at the end of the file.
    pub fn write_all(&mut self, b: &[u8]) {
        self.stream.write(b);
    }

    /// Write some bytes over those at `offset`, and go back to the end.
    pub fn write_at(&mut self, offset: u64, b: &[u8]) {
        if let Channel::Output(f) = &mut self.stream.channel {
            let result = f.seek(SeekFrom::Start(offset)).and_then(|_| f.write_all(b)).and_then(|()| f.seek(SeekFrom::End(0)));
            result.expect("write");
        }
    }
}

/// `text`, a file of characters in lines. At the end of a line `cur` is a space.
#[derive(Default)]
pub struct TextFile {
    pub cur: u8,
    eof: bool,
    eoln: bool,
    stream: Stream,
}

/// The standard file `output`.
pub fn stdout() -> TextFile {
    let stream = Stream { channel: Channel::Screen(Box::new(io::stdout())), ..Stream::default() };
    TextFile { cur: b' ', eof: true, eoln: true, stream }
}

impl Zero for TextFile {
    fn zero() -> Self {
        TextFile { cur: b' ', eof: true, eoln: true, stream: Stream::default() }
    }
}

impl TextFile {
    common!();

    /// `interactive` is Pascal-H's `/I`: the file starts at the end of an
    /// imaginary line, so nothing is read before the program asks for it.
    pub fn reset(&mut self, name: &[u8], interactive: bool) {
        self.stream.open_input(name);
        self.eof = self.stream.failed;
        self.eoln = true;
        self.cur = b' ';
        if !self.eof && !interactive {
            self.get();
        }
    }

    pub fn eoln(&self) -> bool {
        self.eoln
    }

    pub fn get(&mut self) {
        let mut b = [0];
        if self.stream.read(&mut b) {
            self.eoln = b[0] == b'\n';
            self.cur = if self.eoln { b' ' } else { b[0] };
        } else {
            // A last line without a newline still ends.
            self.eof = self.eoln;
            self.eoln = true;
            self.cur = b' ';
        }
    }

    pub fn read_ln(&mut self) {
        while !self.eoln {
            self.get();
        }
        self.get();
    }

    /// Forget what was typed ahead. Input that is not typed is kept.
    pub fn discard_input(&mut self) {}

    pub fn write_char(&mut self, c: u8) {
        self.stream.write(&[c]);
    }

    pub fn write_text(&mut self, s: &[u8]) {
        self.stream.write(s);
    }

    pub fn write_int(&mut self, n: i32, width: i32) {
        self.stream.write(format!("{n:0$}", width.max(0) as usize).as_bytes());
    }

    pub fn write_real(&mut self, x: f64, width: i32, places: i32) {
        let (width, places) = (width.max(0) as usize, places.max(0) as usize);
        self.stream.write(format!("{x:width$.places$}").as_bytes());
    }

    pub fn write_ln(&mut self) {
        self.stream.write(b"\n");
    }
}
