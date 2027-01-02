//! From [`memory`].
//!
//! The memory of a C program, for Rust that `lower.mjs` wrote, and the part of
//! the C library that works on it: strings, formats and files.
//!
//! A pointer is a block and an offset in bytes. A block is what one `malloc`,
//! one variable or one string literal made. Nothing gets from one block into
//! another, a block that has been freed is never used again, and any access
//! that C leaves undefined for one of these reasons stops the program with a
//! message. There is no `unsafe` here. One mistake can go unnoticed: a pointer to
//! a variable of a function that has ended may find a variable of a later one.
//!
//! Memory that C leaves uninitialized is zero, sizes are those of x86-64, and
//! `char` is signed.
//!
//! [`memory`]: crate::memory::Memory

use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::bytes;

use std::cmp::Ordering;
use std::fmt::Write as _;
use std::io::Write as _;
use std::marker::PhantomData;

/// A pointer to a `T`.
pub struct Ptr<T> {
    pub(crate) block: u32,
    pub(crate) offset: u32,
    pub(crate) to: PhantomData<T>,
}

/// What `void *` points to.
pub struct Void;

/// `FILE`, which only the library looks into.
pub struct IoFile;

/// A pointer to a function: a number that the translated program gave it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Function(pub u32);

impl Function {
    pub const NULL: Function = Function(0);

    pub fn is_null(self) -> bool {
        self == Function::NULL
    }
}

// Where the numbers of the blocks of each kind begin. Below them is the heap,
// and 0 is no block.
const LITERALS: u32 = 0x4000_0000;
const LOCALS: u32 = 0x8000_0000;
const FILES: u32 = 0xC000_0000;

// The largest block. An offset has 32 bits and a sign, so that a pointer can be
// before its block.
const LARGEST: u64 = i32::MAX as u64;

pub const STDIN: Ptr<IoFile> = Ptr::new(FILES, 0);
pub const STDOUT: Ptr<IoFile> = Ptr::new(FILES + 1, 0);
pub const STDERR: Ptr<IoFile> = Ptr::new(FILES + 2, 0);

/// The end of a file, as a character.
pub(crate) const EOF: i32 = -1;

/// Something that has a size in memory.
pub trait Stored {
    const SIZE: usize;
}

/// A value that is read and written whole.
pub trait Scalar: Stored + Copy {
    fn load(bytes: &[u8]) -> Self;
    fn store(self, bytes: &mut [u8]);
}

macro_rules! scalars {
    ($($t:ty = $size:literal,)*) => { $(
        impl Stored for $t {
            const SIZE: usize = $size;
        }

        impl Scalar for $t {
            #[inline]
            fn load(bytes: &[u8]) -> Self {
                <$t>::from_le_bytes(bytes.try_into().expect("the size of a number"))
            }

            #[inline]
            fn store(self, bytes: &mut [u8]) {
                bytes.copy_from_slice(&self.to_le_bytes());
            }
        }
    )* };
}
scalars!(i8 = 1, u8 = 1, i16 = 2, u16 = 2, i32 = 4, u32 = 4, i64 = 8, u64 = 8, f32 = 4, f64 = 8,);

impl Stored for Void {
    const SIZE: usize = 1;
}

impl Stored for IoFile {
    const SIZE: usize = 1;
}

impl<T: Stored, const N: usize> Stored for [T; N] {
    const SIZE: usize = N * T::SIZE;
}

impl<T> Stored for Ptr<T> {
    const SIZE: usize = 8;
}

impl<T> Scalar for Ptr<T> {
    #[inline]
    fn load(bytes: &[u8]) -> Self {
        let both = u64::load(bytes);
        Ptr::new((both >> 32) as u32, both as u32)
    }

    #[inline]
    fn store(self, bytes: &mut [u8]) {
        (u64::from(self.block) << 32 | u64::from(self.offset)).store(bytes);
    }
}

impl Stored for Function {
    const SIZE: usize = 8;
}

impl Scalar for Function {
    #[inline]
    fn load(bytes: &[u8]) -> Self {
        Function(u64::load(bytes) as u32)
    }

    #[inline]
    fn store(self, bytes: &mut [u8]) {
        u64::from(self.0).store(bytes);
    }
}

/// A number that C can add to a pointer.
pub trait Count {
    fn count(self) -> i64;
}

macro_rules! counts {
    ($($t:ty)*) => { $(impl Count for $t {
        #[inline]
        fn count(self) -> i64 {
            self as i64
        }
    })* };
}
counts!(i8 u8 i16 u16 i32 u32 i64 u64);

/// The offset `n` elements further. If it dropped high bits, a pointer far
/// outside its block would be inside it again.
#[inline]
fn moved(offset: u32, n: i64, size: i64) -> u32 {
    if let Some(bytes) = n.checked_mul(size) {
        if let Some(to) = i64::from(offset as i32).checked_add(bytes) {
            if to >= i64::from(i32::MIN) && to <= i64::from(i32::MAX) {
                return to as u32;
            }
        }
    }
    panic!("a pointer is too far outside its block")
}

/// The size of a new block, if offsets can reach all of it.
#[inline]
fn fitting(size: u64) -> usize {
    assert!(size <= LARGEST, "a block of memory is too large");
    size as usize
}

impl<T> Ptr<T> {
    pub const fn new(block: u32, offset: u32) -> Self {
        Ptr { block, offset, to: PhantomData }
    }

    /// The number of the block, for those who can only keep a number. It has to
    /// be a pointer to the start of the block.
    pub fn number(self) -> u32 {
        assert!(self.offset == 0, "a pointer into the middle of a block has no number");
        self.block
    }

    /// The start of the block with a number.
    pub fn to(block: u32) -> Self {
        Ptr::new(block, 0)
    }

    /// The pointer as a number. Each block starts at a multiple of all sizes.
    pub fn address(self) -> u64 {
        u64::from(self.block) << 32 | u64::from(self.offset)
    }

    pub const fn null() -> Self {
        Ptr::new(0, 0)
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.block == 0
    }

    /// The same place, as one of another type.
    #[inline]
    pub fn cast<U>(self) -> Ptr<U> {
        Ptr::new(self.block, self.offset)
    }

    /// The field that many bytes into a structure.
    #[inline]
    pub fn field<U>(self, offset: u32) -> Ptr<U> {
        Ptr::new(self.block, self.offset.wrapping_add(offset))
    }
}

impl<T: Stored> Ptr<T> {
    /// The element `n` places after this one, as in `p + n` or `&p[n]`. It can
    /// be outside the block as long as nothing is read or written there.
    #[inline]
    pub fn at(self, n: impl Count) -> Self {
        Ptr::new(self.block, moved(self.offset, n.count(), T::SIZE as i64))
    }

    /// How many elements this one is after `other`, as in `p - q`.
    #[inline]
    pub fn since(self, other: Self) -> i64 {
        assert!(self.block == other.block, "the distance between pointers into different blocks");
        (i64::from(self.offset as i32) - i64::from(other.offset as i32)) / T::SIZE as i64
    }
}

impl<T, const N: usize> Ptr<[T; N]> {
    /// The first element of an array.
    #[inline]
    pub fn elements(self) -> Ptr<T> {
        self.cast()
    }
}

impl<T> Clone for Ptr<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Ptr<T> {}

impl<T> Default for Ptr<T> {
    fn default() -> Self {
        Ptr::null()
    }
}

impl<T> PartialEq for Ptr<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        (self.block, self.offset) == (other.block, other.offset)
    }
}

impl<T> Eq for Ptr<T> {}

impl<T> PartialOrd for Ptr<T> {
    /// Only places in the same block have an order.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.block == other.block).then(|| (self.offset as i32).cmp(&(other.offset as i32)))
    }
}

impl<T> std::fmt::Debug for Ptr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:x}:{}", self.block, self.offset as i32)
    }
}

/// A structure: its size, and where each field is. A pointer to it has a
/// method for each field, which is a pointer to the field. For an array that
/// is a pointer to its first element.
macro_rules! record {
    ($(#[$doc:meta])* $name:ident, $fields:ident: $size:literal { $($field:ident: $type:ty = $offset:literal,)* }) => {
        $(#[$doc])*
        pub struct $name;

        impl Stored for $name {
            const SIZE: usize = $size;
        }

        pub trait $fields {
            $(fn $field(self) -> Ptr<$type>;)*
        }

        impl $fields for Ptr<$name> {
            $(#[inline]
            fn $field(self) -> Ptr<$type> {
                self.field($offset)
            })*
        }
    };
}

/// Where a string literal is among all those of a program, which are in order.
/// The compiler works this out.
pub const fn literal(all: &[&[u8]], text: &[u8]) -> Ptr<i8> {
    let (mut low, mut high) = (0, all.len());
    while low < high {
        let middle = (low + high) / 2;
        let other = all[middle];
        // Each has a zero at its end, which `text` lacks.
        let mut i = 0;
        while i < text.len() && i < other.len() - 1 && text[i] == other[i] {
            i += 1;
        }
        let less = if i == text.len() || i == other.len() - 1 { text.len() < other.len() - 1 } else { text[i] < other[i] };
        if i == text.len() && i == other.len() - 1 {
            return Ptr::new(LITERALS + middle as u32, 0);
        }
        if less {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    panic!("a string that is not in the list")
}

/// A string literal of C.
macro_rules! c {
    ($text:expr) => {
        const { literal(TEXTS, $text) }
    };
}

/// An argument of a function that takes any number of them.
#[derive(Clone, Copy)]
pub enum Argument {
    Number(i64),
    Real(f64),
    Pointer(Ptr<Void>),
}

impl Argument {
    pub fn number(self) -> i64 {
        let Argument::Number(n) = self else { panic!("an argument is no whole number") };
        n
    }

    pub fn real(self) -> f64 {
        let Argument::Real(x) = self else { panic!("an argument is no number with a point") };
        x
    }

    /// C calls a zero a pointer too.
    pub fn pointer(self) -> Ptr<Void> {
        match self {
            Argument::Pointer(p) => p,
            Argument::Number(0) => Ptr::null(),
            _ => panic!("an argument is no pointer"),
        }
    }
}

/// `va_arg` of C.
pub fn next_argument(arguments: &mut &[Argument]) -> Argument {
    let (&first, rest) = arguments.split_first().expect("a function has too few arguments");
    *arguments = rest;
    first
}

macro_rules! arguments {
    ($($t:ty)*) => { $(impl From<$t> for Argument {
        fn from(n: $t) -> Self {
            Argument::Number(n as i64)
        }
    })* };
}
arguments!(i8 u8 i16 u16 i32 u32 i64 u64);

impl From<f64> for Argument {
    fn from(x: f64) -> Self {
        Argument::Real(x)
    }
}

impl<T> From<Ptr<T>> for Argument {
    fn from(p: Ptr<T>) -> Self {
        Argument::Pointer(p.cast())
    }
}

/// An open file. One that is read is in memory as a whole.
pub struct OpenFile {
    pub(crate) data: Vec<u8>,
    pub(crate) at: usize,
    at_end: bool,
    pub(crate) output: Option<Box<dyn std::io::Write>>,
}

pub struct Memory {
    pub(crate) literals: &'static [&'static [u8]],
    pub(crate) heap: Vec<Option<Box<[u8]>>>,
    locals: Vec<Box<[u8]>>,
    pub files: Vec<Option<OpenFile>>,
    error_number: Ptr<i32>,
    error_text: Ptr<i8>,
    /// Where `strtok` goes on.
    pub(crate) word: Ptr<i8>,
}

// The functions of the C library that are methods here. `standalone.mjs` reads
// these lines.
impl Memory {
    /// C: malloc xmalloc calloc xcalloc realloc xrealloc free strlen xstrdup
    /// C: strdup strcpy strncpy strcat strncat strcmp strncmp strcasecmp strchr
    /// C: strrchr index rindex strstr memcpy memmove bcopy memset memcmp bcmp
    /// C: isdigit isspace strtol atoi sprintf snprintf vsprintf vsnprintf
    /// C: fprintf sscanf fopen xfopen fclose xfclose fflush getc fgetc ungetc
    /// C: putc fputs feof fread fwrite fseek xfseek xfseeko ftell xftell xftello
    /// C: remove __errno_location strerror exit abort printf vprintf vfprintf
    /// C: puts putchar perror _setjmp isalpha isupper islower strcspn strtok atof
    /// C: getenv getcwd fseeko ftello isxdigit tolower toupper
    pub fn new(literals: &'static [&'static [u8]]) -> Self {
        let output = |output: Box<dyn std::io::Write>| Some(OpenFile { data: Vec::new(), at: 0, at_end: false, output: Some(output) });
        let mut memory = Memory {
            literals,
            heap: vec![None],
            locals: Vec::new(),
            files: vec![None, output(Box::new(std::io::stdout())), output(Box::new(std::io::stderr()))],
            error_number: Ptr::null(),
            error_text: Ptr::null(),
            word: Ptr::null(),
        };
        memory.error_number = memory.fixed(1);
        memory
    }

    /// The bytes of a block. Nearly every access is to something that `malloc` gave, so that
    /// comes first and is short enough to be inlined everywhere.
    #[inline]
    pub(crate) fn block(&self, block: u32) -> &[u8] {
        match self.heap.get(block as usize) {
            Some(Some(bytes)) => bytes,
            _ => self.other_block(block),
        }
    }

    /// A variable, a string literal, or a mistake.
    #[inline(never)]
    fn other_block(&self, block: u32) -> &[u8] {
        let index = (block & (LITERALS - 1)) as usize;
        match block & FILES {
            0 if block == 0 => panic!("a null pointer is followed"),
            0 => panic!("memory is used after it has been freed"),
            LITERALS => self.literals[index],
            LOCALS => self.locals.get(index).expect("a variable is used after its function has ended"),
            _ => panic!("the inside of a FILE is used"),
        }
    }

    #[inline]
    fn block_mut(&mut self, block: u32) -> &mut [u8] {
        // Returning the bytes from a first `get_mut` does not pass the borrow checker.
        if !self.is_allocated(block) {
            return self.other_block_mut(block);
        }
        match &mut self.heap[block as usize] {
            Some(bytes) => bytes,
            None => unreachable!(),
        }
    }

    /// Whether `malloc` gave the block and nothing has freed it.
    #[inline]
    fn is_allocated(&self, block: u32) -> bool {
        matches!(self.heap.get(block as usize), Some(Some(_)))
    }

    #[inline(never)]
    fn other_block_mut(&mut self, block: u32) -> &mut [u8] {
        let index = (block & (LITERALS - 1)) as usize;
        match block & FILES {
            0 if block == 0 => panic!("a null pointer is followed"),
            0 => panic!("memory is used after it has been freed"),
            LOCALS => match self.locals.get_mut(index) {
                Some(bytes) => bytes,
                None => panic!("a variable is used after its function has ended"),
            },
            _ => panic!("a string literal or a FILE is changed"),
        }
    }

    /// All the bytes from a place to the end of its block.
    pub(crate) fn rest<T>(&self, p: Ptr<T>) -> &[u8] {
        self.block(p.block).get(p.offset as usize..).expect("a pointer is outside its block")
    }

    /// `n` bytes at a place.
    #[inline]
    pub fn bytes<T>(&self, p: Ptr<T>, n: usize) -> &[u8] {
        if n == 0 {
            return &[];
        }
        let start = p.offset as usize;
        self.block(p.block).get(start..start + n).expect("memory is read outside its block")
    }

    #[inline]
    pub fn bytes_mut<T>(&mut self, p: Ptr<T>, n: usize) -> &mut [u8] {
        if n == 0 {
            return &mut [];
        }
        self.place(p, n)
    }

    /// The same where `n` is not 0.
    #[inline]
    pub(crate) fn place<T>(&mut self, p: Ptr<T>, n: usize) -> &mut [u8] {
        let start = p.offset as usize;
        match self.block_mut(p.block).get_mut(start..start + n) {
            Some(bytes) => bytes,
            None => panic!("memory is written outside its block"),
        }
    }

    #[inline]
    pub fn get<T: Scalar>(&self, p: Ptr<T>) -> T {
        T::load(self.bytes(p, T::SIZE))
    }

    #[inline]
    pub fn set<T: Scalar>(&mut self, p: Ptr<T>, value: T) {
        value.store(self.place(p, T::SIZE));
    }

    /// Assign a structure.
    pub fn copy<T: Stored>(&mut self, to: Ptr<T>, from: Ptr<T>) {
        self.memcpy(to.cast(), from.cast(), T::SIZE as u64);
    }

    // Blocks.

    pub(crate) fn add(&mut self, bytes: Box<[u8]>) -> u32 {
        fitting(bytes.len() as u64);
        self.heap.push(Some(bytes));
        let block = self.heap.len() - 1;
        assert!(block < LITERALS as usize, "there are too many blocks of memory");
        block as u32
    }

    /// A variable that lives as long as the program.
    pub fn fixed<T: Stored>(&mut self, n: usize) -> Ptr<T> {
        Ptr::new(self.add(vec![0; fitting((n * T::SIZE) as u64)].into()), 0)
    }

    /// A function that has variables in memory begins.
    pub fn enter(&self) -> usize {
        self.locals.len()
    }

    /// A variable of the function that is running.
    pub fn local<T: Stored>(&mut self, n: usize) -> Ptr<T> {
        self.locals.push(vec![0; fitting((n * T::SIZE) as u64)].into());
        let index = self.locals.len() - 1;
        assert!(index < LITERALS as usize, "there are too many variables in memory");
        Ptr::new(LOCALS + index as u32, 0)
    }

    /// A function ends, and its variables with it.
    pub fn leave(&mut self, frame: usize) {
        self.locals.truncate(frame);
    }

    /// Take over an array from outside, to give it back after one call.
    pub fn borrow<T>(&mut self, array: Box<[u8]>) -> Ptr<T> {
        Ptr::new(self.add(array), 0)
    }

    pub fn give_back<T>(&mut self, lent: Ptr<T>) -> Box<[u8]> {
        self.take(lent.cast())
    }

    pub fn malloc(&mut self, size: u64) -> Ptr<Void> {
        Ptr::new(self.add(vec![0; fitting(size)].into()), 0)
    }

    pub fn xmalloc(&mut self, size: u64) -> Ptr<Void> {
        self.malloc(size)
    }

    pub fn calloc(&mut self, n: u64, size: u64) -> Ptr<Void> {
        self.malloc(n.checked_mul(size).expect("a block of memory is too large"))
    }

    pub fn xcalloc(&mut self, n: u64, size: u64) -> Ptr<Void> {
        self.calloc(n, size)
    }

    pub fn realloc(&mut self, p: Ptr<Void>, size: u64) -> Ptr<Void> {
        if p.is_null() {
            return self.malloc(size);
        }
        let mut bytes = self.take(p).into_vec();
        bytes.resize(fitting(size), 0);
        Ptr::new(self.add(bytes.into()), 0)
    }

    pub fn xrealloc(&mut self, p: Ptr<Void>, size: u64) -> Ptr<Void> {
        self.realloc(p, size)
    }

    pub(crate) fn take(&mut self, p: Ptr<Void>) -> Box<[u8]> {
        assert!(p.offset == 0 && p.block < LITERALS, "what is freed is not from malloc");
        self.heap[p.block as usize].take().expect("memory is freed twice")
    }

    pub fn free(&mut self, p: Ptr<Void>) {
        if !p.is_null() {
            self.take(p);
        }
    }

    // Strings.

    /// The characters of a string, without the zero.
    pub fn text(&self, s: Ptr<i8>) -> &[u8] {
        let rest = self.rest(s);
        &rest[..rest.iter().position(|&c| c == 0).expect("a string has no end")]
    }

    /// Write a string and its zero.
    pub fn set_text(&mut self, to: Ptr<i8>, text: &[u8]) {
        let place = self.bytes_mut(to, text.len() + 1);
        place[..text.len()].copy_from_slice(text);
        place[text.len()] = 0;
    }

    /// A new string.
    pub fn new_text(&mut self, text: &[u8]) -> Ptr<i8> {
        let s = self.malloc(text.len() as u64 + 1).cast();
        self.set_text(s, text);
        s
    }

    pub fn strlen(&self, s: Ptr<i8>) -> u64 {
        self.text(s).len() as u64
    }

    pub fn xstrdup(&mut self, s: Ptr<i8>) -> Ptr<i8> {
        let text = self.text(s).to_vec();
        self.new_text(&text)
    }

    pub fn strdup(&mut self, s: Ptr<i8>) -> Ptr<i8> {
        self.xstrdup(s)
    }

    pub fn strcpy(&mut self, to: Ptr<i8>, from: Ptr<i8>) -> Ptr<i8> {
        let text = self.text(from).to_vec();
        self.set_text(to, &text);
        to
    }

    pub fn strncpy(&mut self, to: Ptr<i8>, from: Ptr<i8>, n: u64) -> Ptr<i8> {
        let mut text = self.start_of(from, n).to_vec();
        text.resize(n as usize, 0);
        self.bytes_mut(to, n as usize).copy_from_slice(&text);
        to
    }

    /// At most `n` characters of a string, which then needs no end.
    fn start_of(&self, s: Ptr<i8>, n: u64) -> &[u8] {
        if n == 0 {
            return &[];
        }
        let rest = self.rest(s);
        let most = &rest[..rest.len().min(n as usize)];
        match most.iter().position(|&c| c == 0) {
            Some(end) => &most[..end],
            None => {
                assert!(most.len() == n as usize, "a string has no end");
                most
            }
        }
    }

    pub fn strcat(&mut self, to: Ptr<i8>, from: Ptr<i8>) -> Ptr<i8> {
        self.strcpy(to.at(self.strlen(to)), from);
        to
    }

    pub fn strncat(&mut self, to: Ptr<i8>, from: Ptr<i8>, n: u64) -> Ptr<i8> {
        let text = self.start_of(from, n).to_vec();
        self.set_text(to.at(self.strlen(to)), &text);
        to
    }

    pub fn strcmp(&self, a: Ptr<i8>, b: Ptr<i8>) -> i32 {
        self.text(a).cmp(self.text(b)) as i32
    }

    pub fn strncmp(&self, a: Ptr<i8>, b: Ptr<i8>, n: u64) -> i32 {
        self.start_of(a, n).cmp(self.start_of(b, n)) as i32
    }

    pub fn strcasecmp(&self, a: Ptr<i8>, b: Ptr<i8>) -> i32 {
        self.text(a).to_ascii_lowercase().cmp(&self.text(b).to_ascii_lowercase()) as i32
    }

    /// The first place of a character, where the zero at the end counts too.
    pub fn strchr(&self, s: Ptr<i8>, c: i32) -> Ptr<i8> {
        let text = self.text(s);
        let place = if c as u8 == 0 { Some(text.len()) } else { text.iter().position(|&other| other == c as u8) };
        place.map_or(Ptr::null(), |i| s.at(i as u64))
    }

    pub fn strrchr(&self, s: Ptr<i8>, c: i32) -> Ptr<i8> {
        let text = self.text(s);
        let place = if c as u8 == 0 { Some(text.len()) } else { text.iter().rposition(|&other| other == c as u8) };
        place.map_or(Ptr::null(), |i| s.at(i as u64))
    }

    pub fn index(&self, s: Ptr<i8>, c: i32) -> Ptr<i8> {
        self.strchr(s, c)
    }

    pub fn rindex(&self, s: Ptr<i8>, c: i32) -> Ptr<i8> {
        self.strrchr(s, c)
    }

    pub fn strstr(&self, s: Ptr<i8>, part: Ptr<i8>) -> Ptr<i8> {
        let (text, part) = (self.text(s), self.text(part));
        if part.is_empty() {
            return s;
        }
        text.windows(part.len()).position(|w| w == part).map_or(Ptr::null(), |i| s.at(i as u64))
    }

    pub fn memcpy(&mut self, to: Ptr<Void>, from: Ptr<Void>, n: u64) -> Ptr<Void> {
        let bytes = self.bytes(from, n as usize).to_vec();
        self.bytes_mut(to, n as usize).copy_from_slice(&bytes);
        to
    }

    pub fn memmove(&mut self, to: Ptr<Void>, from: Ptr<Void>, n: u64) -> Ptr<Void> {
        self.memcpy(to, from, n)
    }

    pub fn bcopy(&mut self, from: Ptr<Void>, to: Ptr<Void>, n: u64) {
        self.memcpy(to, from, n);
    }

    pub fn memset(&mut self, to: Ptr<Void>, c: i32, n: u64) -> Ptr<Void> {
        self.bytes_mut(to, n as usize).fill(c as u8);
        to
    }

    pub fn memcmp(&self, a: Ptr<Void>, b: Ptr<Void>, n: u64) -> i32 {
        self.bytes(a, n as usize).cmp(self.bytes(b, n as usize)) as i32
    }

    pub fn bcmp(&self, a: Ptr<Void>, b: Ptr<Void>, n: u64) -> i32 {
        self.memcmp(a, b, n)
    }

    pub fn isdigit(&self, c: i32) -> i32 {
        i32::from((48..58).contains(&c))
    }

    pub fn isspace(&self, c: i32) -> i32 {
        i32::from(c == 32 || (9..14).contains(&c))
    }

    pub fn isupper(&self, c: i32) -> i32 {
        i32::from((65..91).contains(&c))
    }

    pub fn islower(&self, c: i32) -> i32 {
        i32::from((97..123).contains(&c))
    }

    pub fn isalpha(&self, c: i32) -> i32 {
        self.isupper(c) | self.islower(c)
    }

    pub fn isxdigit(&self, c: i32) -> i32 {
        self.isdigit(c) | i32::from((65..71).contains(&c) || (97..103).contains(&c))
    }

    pub fn tolower(&self, c: i32) -> i32 {
        c + 32 * self.isupper(c)
    }

    pub fn toupper(&self, c: i32) -> i32 {
        c - 32 * self.islower(c)
    }

    /// How many characters come before the first that is one of `stops`.
    pub fn strcspn(&self, s: Ptr<i8>, stops: Ptr<i8>) -> u64 {
        let (text, stops) = (self.text(s), self.text(stops));
        text.iter().position(|c| stops.contains(c)).unwrap_or(text.len()) as u64
    }

    /// The next word of a string, which ends where one of `between` stands.
    pub fn strtok(&mut self, s: Ptr<i8>, between: Ptr<i8>) -> Ptr<i8> {
        let start = if s.is_null() { self.word } else { s };
        if start.is_null() {
            return start;
        }
        let (text, between) = (self.text(start), self.text(between));
        let Some(first) = text.iter().position(|c| !between.contains(c)) else {
            self.word = Ptr::null();
            return self.word;
        };
        let end = text[first..].iter().position(|c| between.contains(c)).map(|n| first + n);
        self.word = end.map_or(Ptr::null(), |end| start.at(end as u64 + 1));
        if let Some(end) = end {
            self.set(start.at(end as u64), 0);
        }
        start.at(first as u64)
    }

    // Numbers.

    pub fn strtol(&mut self, s: Ptr<i8>, end: Ptr<Ptr<i8>>, base: i32) -> i64 {
        let text = self.text(s);
        let spaces = text.iter().take_while(|&&c| is_white(c)).count();
        let (length, value) = read_integer(&text[spaces..], base as u32).unwrap_or((0, 0));
        if !end.is_null() {
            self.set(end, if length == 0 { s } else { s.at((spaces + length) as u64) });
        }
        value.clamp(i64::MIN.into(), i64::MAX.into()) as i64
    }

    pub fn atoi(&mut self, s: Ptr<i8>) -> i32 {
        self.strtol(s, Ptr::null(), 10) as i32
    }

    /// The number that a string starts with, in decimal notation.
    pub fn atof(&self, s: Ptr<i8>) -> f64 {
        let text = self.text(s);
        let text = &text[text.iter().take_while(|&&c| is_white(c)).count()..];
        let digits = |from: usize| text[from.min(text.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
        let sign = usize::from(matches!(text.first(), Some(b'+' | b'-')));
        let whole = digits(sign);
        let mut end = sign + whole;
        let part = if text.get(end) == Some(&b'.') { digits(end + 1) } else { 0 };
        if whole + part == 0 {
            return 0.0;
        }
        if text.get(end) == Some(&b'.') {
            end += 1 + part;
        }
        if matches!(text.get(end), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(text.get(end + 1), Some(b'+' | b'-')));
            let power = digits(end + 1 + sign);
            end += if power > 0 { 1 + sign + power } else { 0 };
        }
        std::str::from_utf8(&text[..end]).unwrap().parse().unwrap()
    }

    // Formats.

    /// What `printf` writes.
    pub fn format(&self, format: Ptr<i8>, arguments: &[Argument]) -> Vec<u8> {
        let format = self.text(format);
        let mut out = Vec::new();
        let mut arguments = arguments.iter();
        let mut i = 0;
        while i < format.len() {
            if format[i] != b'%' {
                out.push(format[i]);
                i += 1;
                continue;
            }
            let (directive, length) = Directive::read(&format[i + 1..]);
            i += 1 + length;
            directive.write(self, &mut arguments, &mut out);
        }
        out
    }

    pub fn sprintf(&mut self, to: Ptr<i8>, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        let text = self.format(format, arguments);
        self.set_text(to, &text);
        text.len() as i32
    }

    pub fn snprintf(&mut self, to: Ptr<i8>, n: u64, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        let text = self.format(format, arguments);
        if n > 0 {
            self.set_text(to, &text[..text.len().min(n as usize - 1)]);
        }
        text.len() as i32
    }

    pub fn vsprintf(&mut self, to: Ptr<i8>, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        self.sprintf(to, format, arguments)
    }

    pub fn vsnprintf(&mut self, to: Ptr<i8>, n: u64, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        self.snprintf(to, n, format, arguments)
    }

    pub fn fprintf(&mut self, file: Ptr<IoFile>, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        let text = self.format(format, arguments);
        self.write(file, &text);
        text.len() as i32
    }

    pub fn vfprintf(&mut self, file: Ptr<IoFile>, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        self.fprintf(file, format, arguments)
    }

    pub fn printf(&mut self, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        self.fprintf(STDOUT, format, arguments)
    }

    pub fn vprintf(&mut self, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        self.fprintf(STDOUT, format, arguments)
    }

    pub fn sscanf(&mut self, s: Ptr<i8>, format: Ptr<i8>, arguments: &[Argument]) -> i32 {
        let text = self.text(s).to_vec();
        let format = self.text(format).to_vec();
        let mut arguments = arguments.iter();
        let (mut at, mut i, mut found) = (0, 0, 0);
        let spaces = |at: usize| at + text[at..].iter().take_while(|&&c| is_white(c)).count();
        while i < format.len() {
            if is_white(format[i]) {
                at = spaces(at);
                i += 1;
                continue;
            }
            if format[i] != b'%' {
                if text.get(at) != Some(&format[i]) {
                    break;
                }
                at += 1;
                i += 1;
                continue;
            }
            let (directive, length) = Directive::read(&format[i + 1..]);
            i += 1 + length;
            let set = (directive.kind == b'[').then(|| CharacterSet::read(&format, &mut i));
            if directive.kind == b'n' {
                directive.store(self, arguments.next(), at as i64);
                continue;
            }
            if !matches!(directive.kind, b'c' | b'[') {
                at = spaces(at);
            }
            if at >= text.len() {
                return if found == 0 { EOF } else { found };
            }
            let most = &text[at..text.len().min(at + directive.width.unwrap_or(text.len()))];
            let length = match directive.kind {
                b'd' | b'i' | b'u' | b'x' | b'X' | b'o' => {
                    let base = match directive.kind {
                        b'i' => 0,
                        b'x' | b'X' => 16,
                        b'o' => 8,
                        _ => 10,
                    };
                    let Some((length, value)) = read_integer(most, base) else { break };
                    directive.store(self, arguments.next(), value as i64);
                    length
                }
                b'e' | b'f' | b'g' => {
                    let Some((length, value)) = read_real(most) else { break };
                    let Some(Argument::Pointer(to)) = arguments.next() else { panic!("sscanf has too few arguments") };
                    if directive.long {
                        self.set(to.cast(), value);
                    } else {
                        // C rounds once, from the text to the short number.
                        let text = std::str::from_utf8(&most[..length]).expect("a number");
                        self.set(to.cast(), text.parse::<f32>().unwrap_or(value as f32));
                    }
                    length
                }
                b's' | b'[' => {
                    let wanted = |c: u8| set.as_ref().map_or(!is_white(c), |set| set.has(c));
                    let length = most.iter().take_while(|&&c| wanted(c)).count();
                    if length == 0 {
                        break;
                    }
                    let Some(Argument::Pointer(to)) = arguments.next() else { panic!("sscanf has too few arguments") };
                    self.set_text(to.cast(), &most[..length]);
                    length
                }
                b'c' => {
                    let length = directive.width.unwrap_or(1).min(most.len());
                    let Some(Argument::Pointer(to)) = arguments.next() else { panic!("sscanf has too few arguments") };
                    self.bytes_mut(*to, length).copy_from_slice(&most[..length]);
                    length
                }
                kind => panic!("sscanf has no %{}", kind as char),
            };
            at += length;
            found += 1;
        }
        found
    }

    // Files.

    /// Open a file by name, for reading (`r`) or for writing (`w`).
    pub fn fopen(&mut self, name: Ptr<i8>, mode: Ptr<i8>) -> Ptr<IoFile> {
        let path = path_of(self.text(name));
        let file = if self.text(mode).starts_with(b"r") {
            std::fs::read(path).map(|data| OpenFile { data, at: 0, at_end: false, output: None })
        } else {
            std::fs::File::create(path).map(|file| {
                let output: Option<Box<dyn std::io::Write>> = Some(Box::new(std::io::BufWriter::new(file)));
                OpenFile { data: Vec::new(), at: 0, at_end: false, output }
            })
        };
        match file {
            Ok(file) => {
                self.files.push(Some(file));
                Ptr::new(FILES + self.files.len() as u32 - 1, 0)
            }
            Err(error) => {
                self.set(self.error_number, error.raw_os_error().unwrap_or(5));
                Ptr::null()
            }
        }
    }

    pub fn xfopen(&mut self, name: Ptr<i8>, mode: Ptr<i8>) -> Ptr<IoFile> {
        let file = self.fopen(name, mode);
        if file.is_null() {
            let error = std::io::Error::from_raw_os_error(self.get(self.error_number));
            eprintln!("fatal: {}: {error}", String::from_utf8_lossy(self.text(name)));
            std::process::exit(1);
        }
        file
    }

    pub(crate) fn file(&mut self, file: Ptr<IoFile>) -> &mut OpenFile {
        assert!(file.block >= FILES, "a null pointer is used as a file");
        self.files[(file.block - FILES) as usize].as_mut().expect("a file is used after it has been closed")
    }

    fn write(&mut self, file: Ptr<IoFile>, bytes: &[u8]) -> bool {
        let output = self.file(file).output.as_mut().expect("a file that is open for reading is written");
        output.write_all(bytes).is_ok()
    }

    pub fn fclose(&mut self, file: Ptr<IoFile>) -> i32 {
        let ok = self.file(file).output.as_mut().is_none_or(|output| output.flush().is_ok());
        self.files[(file.block - FILES) as usize] = None;
        while self.files.last().is_some_and(|last| last.is_none()) {
            self.files.pop();
        }
        if ok { 0 } else { EOF }
    }

    pub fn xfclose(&mut self, file: Ptr<IoFile>, _name: Ptr<i8>) {
        self.fclose(file);
    }

    pub fn fflush(&mut self, file: Ptr<IoFile>) -> i32 {
        if self.file(file).output.as_mut().is_none_or(|output| output.flush().is_ok()) { 0 } else { EOF }
    }

    pub fn getc(&mut self, file: Ptr<IoFile>) -> i32 {
        let file = self.file(file);
        let c = file.data.get(file.at).map_or(EOF, |&c| c.into());
        file.at += usize::from(c != EOF);
        file.at_end |= c == EOF;
        c
    }

    pub fn fgetc(&mut self, file: Ptr<IoFile>) -> i32 {
        self.getc(file)
    }

    /// Put back the character that was read last.
    pub fn ungetc(&mut self, c: i32, file: Ptr<IoFile>) -> i32 {
        if c == EOF {
            return EOF;
        }
        let file = self.file(file);
        file.at -= 1;
        assert!(i32::from(file.data[file.at]) == c, "ungetc puts back something else than was read");
        file.at_end = false;
        c
    }

    pub fn putc(&mut self, c: i32, file: Ptr<IoFile>) -> i32 {
        if self.write(file, &[c as u8]) { i32::from(c as u8) } else { EOF }
    }

    pub fn fputs(&mut self, s: Ptr<i8>, file: Ptr<IoFile>) -> i32 {
        let text = self.text(s).to_vec();
        if self.write(file, &text) { 1 } else { EOF }
    }

    pub fn puts(&mut self, s: Ptr<i8>) -> i32 {
        self.fputs(s, STDOUT);
        self.putc(10, STDOUT)
    }

    pub fn putchar(&mut self, c: i32) -> i32 {
        self.putc(c, STDOUT)
    }

    pub fn feof(&mut self, file: Ptr<IoFile>) -> i32 {
        self.file(file).at_end.into()
    }

    pub fn fread(&mut self, to: Ptr<Void>, size: u64, n: u64, file: Ptr<IoFile>) -> u64 {
        let wanted = (size * n) as usize;
        let file = self.file(file);
        let start = file.at.min(file.data.len());
        let bytes = file.data[start..file.data.len().min(start + wanted)].to_vec();
        file.at = start + bytes.len();
        file.at_end |= bytes.len() < wanted;
        self.bytes_mut(to, bytes.len()).copy_from_slice(&bytes);
        (bytes.len() as u64).checked_div(size).unwrap_or(0)
    }

    pub fn fwrite(&mut self, from: Ptr<Void>, size: u64, n: u64, file: Ptr<IoFile>) -> u64 {
        let bytes = self.bytes(from, (size * n) as usize).to_vec();
        if self.write(file, &bytes) { n } else { 0 }
    }

    pub fn fseek(&mut self, file: Ptr<IoFile>, offset: i64, from: i32) -> i32 {
        let file = self.file(file);
        assert!(file.output.is_none(), "a file that is written is not written in order");
        let base = match from {
            0 => 0,
            1 => file.at,
            _ => file.data.len(),
        };
        let Ok(place) = usize::try_from(base as i64 + offset) else { return -1 };
        file.at = place;
        file.at_end = false;
        0
    }

    pub fn fseeko(&mut self, file: Ptr<IoFile>, offset: i64, from: i32) -> i32 {
        self.fseek(file, offset, from)
    }

    pub fn ftello(&mut self, file: Ptr<IoFile>) -> i64 {
        self.ftell(file)
    }

    pub fn xfseek(&mut self, file: Ptr<IoFile>, offset: i64, from: i32, _name: Ptr<i8>) {
        assert!(self.fseek(file, offset, from) == 0, "a place before the start of a file");
    }

    pub fn xfseeko(&mut self, file: Ptr<IoFile>, offset: i64, from: i32, name: Ptr<i8>) {
        self.xfseek(file, offset, from, name);
    }

    pub fn ftell(&mut self, file: Ptr<IoFile>) -> i64 {
        self.file(file).at as i64
    }

    pub fn xftell(&mut self, file: Ptr<IoFile>, _name: Ptr<i8>) -> i64 {
        self.ftell(file)
    }

    pub fn xftello(&mut self, file: Ptr<IoFile>, _name: Ptr<i8>) -> i64 {
        self.ftell(file)
    }

    pub fn remove(&mut self, name: Ptr<i8>) -> i32 {
        if std::fs::remove_file(path_of(self.text(name))).is_ok() { 0 } else { -1 }
    }

    /// A variable of the environment, in memory that stays.
    pub fn getenv(&mut self, name: Ptr<i8>) -> Ptr<i8> {
        let Some(value) = std::env::var_os(path_of(self.text(name))) else { return Ptr::null() };
        let bytes = value.into_encoded_bytes();
        let copy = self.fixed::<i8>(bytes.len() + 1);
        self.set_text(copy, &bytes);
        copy
    }

    /// The path of the current directory, if there is room for it.
    pub fn getcwd(&mut self, to: Ptr<i8>, room: u64) -> Ptr<i8> {
        let Ok(path) = std::env::current_dir() else { return Ptr::null() };
        let bytes = path.into_os_string().into_encoded_bytes();
        if bytes.len() as u64 >= room {
            return Ptr::null();
        }
        self.set_text(to, &bytes);
        to
    }

    // Errors and the end.

    pub fn __errno_location(&self) -> Ptr<i32> {
        self.error_number
    }

    pub fn strerror(&mut self, number: i32) -> Ptr<i8> {
        let text = std::io::Error::from_raw_os_error(number).to_string();
        // Rust adds the number.
        let text = text.split(" (os error").next().unwrap_or_default().to_owned();
        self.free(self.error_text.cast());
        self.error_text = self.new_text(text.as_bytes());
        self.error_text
    }

    pub fn perror(&mut self, about: Ptr<i8>) {
        let error = self.strerror(self.get(self.error_number));
        let line = [self.text(about), b": ", self.text(error), b"\n"].concat();
        self.write(STDERR, &line);
    }

    /// The arguments of `main`.
    pub fn arguments(&mut self) -> (i32, Ptr<Ptr<i8>>) {
        let arguments: Vec<_> = std::env::args().map(|argument| self.new_text(argument.as_bytes())).collect();
        let array = self.fixed(arguments.len() + 1);
        for (i, &argument) in arguments.iter().enumerate() {
            self.set(array.at(i as u64), argument);
        }
        (arguments.len() as i32, array)
    }

    fn flush_files(&mut self) {
        for file in self.files.iter_mut().flatten() {
            if let Some(output) = &mut file.output {
                // The program ends anyway, so there is nobody to tell.
                let _ = output.flush();
            }
        }
    }

    /// Only the first return of `setjmp` is here: nothing can jump back to it.
    pub fn _setjmp<T>(&self, _place: Ptr<T>) -> i32 {
        0
    }

    pub fn exit(&mut self, status: i32) -> ! {
        self.flush_files();
        std::process::exit(status)
    }

    pub fn abort(&mut self) -> ! {
        self.flush_files();
        std::process::abort()
    }
}

fn is_white(c: u8) -> bool {
    c == b' ' || (9..14).contains(&c)
}

#[cfg(unix)]
fn path_of(name: &[u8]) -> &std::path::Path {
    use std::os::unix::ffi::OsStrExt;
    std::path::Path::new(std::ffi::OsStr::from_bytes(name))
}

/// Read a whole number, and say how long it is. Base 0 is for one that says
/// its base by how it begins.
fn read_integer(text: &[u8], base: u32) -> Option<(usize, i128)> {
    let sign = usize::from(matches!(text.first(), Some(b'+' | b'-')));
    let digits = &text[sign..];
    let has_x = digits.len() > 2 && digits[0] == b'0' && digits[1] | 32 == b'x' && digits[2].is_ascii_hexdigit();
    let (skip, base) = match base {
        0 | 16 if has_x => (2, 16),
        0 if digits.first() == Some(&b'0') => (0, 8),
        0 => (0, 10),
        _ => (0, base),
    };
    let values = digits[skip..].iter().map_while(|&c| (c as char).to_digit(base));
    let (n, value) = values.fold((0, 0i128), |(n, value), d| (n + 1, value.saturating_mul(base.into()).saturating_add(d.into())));
    (n > 0).then(|| (sign + skip + n, if text[0] == b'-' { -value } else { value }))
}

/// Read a number with a decimal point, and say how long it is.
fn read_real(text: &[u8]) -> Option<(usize, f64)> {
    let digits = |from: usize| text[from.min(text.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
    let mut end = usize::from(matches!(text.first(), Some(b'+' | b'-')));
    let whole = digits(end);
    end += whole;
    let mut part = 0;
    if text.get(end) == Some(&b'.') {
        part = digits(end + 1);
        end += usize::from(whole + part > 0) + part;
    }
    if whole + part == 0 {
        return None;
    }
    if text.get(end).is_some_and(|c| c | 32 == b'e') {
        let sign = usize::from(matches!(text.get(end + 1), Some(b'+' | b'-')));
        let power = digits(end + 1 + sign);
        if power > 0 {
            end += 1 + sign + power;
        }
    }
    Some((end, std::str::from_utf8(&text[..end]).ok()?.parse().ok()?))
}

/// The characters between the brackets of a `%[`.
pub struct CharacterSet {
    pub(crate) ranges: Vec<(u8, u8)>,
    pub(crate) others: bool,
}

impl CharacterSet {
    /// Read one from place `i` in a format, and go past it.
    pub(crate) fn read(format: &[u8], i: &mut usize) -> Self {
        let others = format.get(*i) == Some(&b'^');
        *i += usize::from(others);
        let mut set = CharacterSet { ranges: Vec::new(), others };
        let start = *i;
        // A bracket that comes first is one of the characters.
        while *i == start || format.get(*i) != Some(&b']') {
            let first = *format.get(*i).expect("a format ends in the middle of a set");
            let last = match format.get(*i + 1..*i + 3) {
                Some(&[b'-', last]) if last != b']' => last,
                _ => first,
            };
            *i += if last == first { 1 } else { 3 };
            set.ranges.push((first, last));
        }
        *i += 1;
        set
    }

    pub(crate) fn has(&self, c: u8) -> bool {
        self.ranges.iter().any(|&(first, last)| (first..=last).contains(&c)) != self.others
    }
}

/// What a `%` in a format asks for.
#[derive(Default)]
pub struct Directive {
    pub(crate) left: bool,
    pub(crate) plus: bool,
    pub(crate) space: bool,
    zeros: bool,
    pub(crate) other: bool,
    pub(crate) width: Option<usize>,
    pub(crate) precision: Option<usize>,
    pub(crate) long: bool,
    pub(crate) short: bool,
    pub(crate) kind: u8,
    width_given: bool,
    precision_given: bool,
}

impl Directive {
    /// Read one from after its `%`, and say how long it is.
    pub(crate) fn read(text: &[u8]) -> (Self, usize) {
        let mut directive = Directive::default();
        let mut i = 0;
        loop {
            match text.get(i) {
                Some(b'-') => directive.left = true,
                Some(b'+') => directive.plus = true,
                Some(b' ') => directive.space = true,
                Some(b'0') => directive.zeros = true,
                Some(b'#') => directive.other = true,
                _ => break,
            }
            i += 1;
        }
        let number = |i: &mut usize| {
            let start = *i;
            while text.get(*i).is_some_and(u8::is_ascii_digit) {
                *i += 1;
            }
            text[start..*i].iter().fold(0, |n, c| 10 * n + usize::from(c - b'0'))
        };
        if text.get(i) == Some(&b'*') {
            directive.width_given = true;
            i += 1;
        } else if text.get(i).is_some_and(u8::is_ascii_digit) {
            directive.width = Some(number(&mut i));
        }
        if text.get(i) == Some(&b'.') {
            i += 1;
            if text.get(i) == Some(&b'*') {
                directive.precision_given = true;
                i += 1;
            } else {
                directive.precision = Some(number(&mut i));
            }
        }
        while let Some(c @ (b'l' | b'h' | b'z')) = text.get(i) {
            directive.long |= *c != b'h';
            directive.short |= *c == b'h';
            i += 1;
        }
        directive.kind = *text.get(i).expect("a format ends in the middle of a directive");
        (directive, i + 1)
    }

    /// Store a whole number that `scanf` found.
    fn store(&self, memory: &mut Memory, to: Option<&Argument>, value: i64) {
        let Some(Argument::Pointer(to)) = to else { panic!("sscanf has too few arguments") };
        if self.long {
            memory.set(to.cast(), value);
        } else if self.short {
            memory.set(to.cast(), value as i16);
        } else {
            memory.set(to.cast(), value as i32);
        }
    }

    fn write(mut self, memory: &Memory, arguments: &mut std::slice::Iter<Argument>, out: &mut Vec<u8>) {
        if self.kind == b'%' {
            out.push(b'%');
            return;
        }
        let mut next = || *arguments.next().expect("a format has too few arguments");
        let whole = |argument: Argument| match argument {
            Argument::Number(n) => n,
            _ => panic!("a format wants a whole number"),
        };
        if self.width_given {
            let width = whole(next());
            self.left |= width < 0;
            self.width = Some(width.unsigned_abs() as usize);
        }
        if self.precision_given {
            self.precision = usize::try_from(whole(next())).ok();
        }
        let argument = next();
        let mut sign = String::new();
        let mut body: Vec<u8>;
        let mut is_number = true;
        match self.kind {
            b'd' | b'i' => {
                let n = whole(argument);
                let n = if self.long { n } else if self.short { (n as i16).into() } else { (n as i32).into() };
                sign = self.sign(n < 0);
                body = n.unsigned_abs().to_string().into();
            }
            b'u' | b'x' | b'X' | b'o' => {
                let n = whole(argument);
                let n = if self.long { n as u64 } else if self.short { (n as u16).into() } else { (n as u32).into() };
                body = match self.kind {
                    b'u' => n.to_string(),
                    b'x' => format!("{n:x}"),
                    b'X' => format!("{n:X}"),
                    _ => format!("{n:o}"),
                }
                .into();
                if self.other && n != 0 && self.kind != b'u' {
                    sign = if self.kind == b'o' { "0".into() } else { format!("0{}", self.kind as char) };
                }
            }
            b'e' | b'E' | b'f' | b'g' | b'G' => {
                let Argument::Real(x) = argument else { panic!("a format wants a number with a point") };
                sign = self.sign(x.is_sign_negative() && !x.is_nan());
                body = self.real(x.abs()).into();
                self.precision = None;
            }
            b'c' => {
                body = vec![whole(argument) as u8];
                is_number = false;
            }
            b's' => {
                let Argument::Pointer(s) = argument else { panic!("a format wants a string") };
                let s = s.cast();
                body = match self.precision {
                    _ if s.is_null() => b"(null)".to_vec(),
                    Some(most) => memory.start_of(s, most as u64).to_vec(),
                    None => memory.text(s).to_vec(),
                };
                is_number = false;
            }
            kind => panic!("printf has no %{}", kind as char),
        }
        if is_number {
            if let Some(least) = self.precision {
                // No digits are a zero that is not asked for.
                if least == 0 && body == b"0" {
                    body.clear();
                }
                body.splice(..0, vec![b'0'; least.saturating_sub(body.len())]);
                self.zeros = false;
            }
        }
        let missing = self.width.unwrap_or(0).saturating_sub(sign.len() + body.len());
        let zeros = self.zeros && !self.left && is_number;
        if !self.left && !zeros {
            out.resize(out.len() + missing, b' ');
        }
        out.extend(sign.bytes());
        if zeros {
            out.resize(out.len() + missing, b'0');
        }
        out.extend(body);
        if self.left {
            out.resize(out.len() + missing, b' ');
        }
    }

    pub(crate) fn sign(&self, negative: bool) -> String {
        match () {
            () if negative => "-",
            () if self.plus => "+",
            () if self.space => " ",
            () => "",
        }
        .into()
    }

    /// The digits of a number that is not negative.
    pub(crate) fn real(&mut self, x: f64) -> String {
        if !x.is_finite() {
            self.zeros = false;
            return if x.is_nan() { "nan" } else { "inf" }.into();
        }
        let precision = self.precision.unwrap_or(6);
        let with_power = |x: f64, precision: usize| {
            let text = format!("{x:.precision$e}");
            let (digits, power) = text.split_once('e').expect("a power of ten");
            (digits.to_owned(), power.parse::<i32>().expect("a power of ten"))
        };
        let join = |digits: &str, power: i32| {
            let mut text = digits.to_owned();
            write!(text, "e{}{:02}", if power < 0 { '-' } else { '+' }, power.abs()).expect("room for a power of ten");
            text
        };
        let short = |digits: String| match digits.contains('.') && !self.other {
            true => digits.trim_end_matches('0').trim_end_matches('.').to_owned(),
            false => digits,
        };
        let text = match self.kind | 32 {
            b'f' => format!("{x:.precision$}"),
            b'e' => {
                let (digits, power) = with_power(x, precision);
                join(&digits, power)
            }
            _ => {
                let precision = precision.max(1);
                let (digits, power) = with_power(x, precision - 1);
                if power < -4 || power >= precision as i32 {
                    join(&short(digits), power)
                } else {
                    short(format!("{x:.*}", (precision as i32 - 1 - power) as usize))
                }
            }
        };
        if self.kind.is_ascii_uppercase() { text.to_uppercase() } else { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) static TEXTS: &[&[u8]] = &[b"\0", b"a\0", b"ab\0", b"b\0"];

    record! {
        Pair, PairFields: 16 { left: i32 = 0, bytes: u8 = 4, right: Ptr<Pair> = 8, }
    }

    pub(crate) fn formatted(format: &[u8], arguments: &[Argument]) -> String {
        let mut memory = Memory::new(TEXTS);
        let format = memory.new_text(format);
        String::from_utf8(memory.format(format, arguments)).unwrap()
    }

    #[test]
    fn literals_are_found() {
        let memory = Memory::new(TEXTS);
        assert_eq!(memory.text(c!(b"")), b"");
        assert_eq!(memory.text(c!(b"ab")), b"ab");
        assert_eq!(memory.strcmp(c!(b"a"), c!(b"ab")), -1);
        assert_eq!(c!(b"b"), c!(b"b"));
    }

    #[test]
    fn records_point_to_their_fields() {
        let mut memory = Memory::new(TEXTS);
        let pairs = memory.malloc(32).cast::<Pair>();
        let second = pairs.at(1);
        memory.set(second.left(), -5);
        memory.set(second.bytes().at(3), 9);
        memory.set(pairs.right(), second);
        assert_eq!(memory.get(memory.get(pairs.right()).left()), -5);
        assert_eq!(second.since(pairs), 1);
        assert!(pairs < second && pairs.at(2).at(-1) == second);
        memory.copy(pairs, second);
        assert_eq!(memory.get(pairs.left()), -5);
        assert_eq!(memory.get(pairs.bytes().at(3)), 9);
        assert!(memory.get(pairs.right()).is_null());
    }

    #[test]
    #[should_panic(expected = "freed twice")]
    fn memory_is_freed_once() {
        let mut memory = Memory::new(TEXTS);
        let p = memory.malloc(1);
        memory.free(p);
        memory.free(p);
    }

    #[test]
    #[should_panic(expected = "after it has been freed")]
    fn freed_memory_stays_freed() {
        let mut memory = Memory::new(TEXTS);
        let p = memory.malloc(4).cast::<i32>();
        memory.free(p.cast());
        memory.malloc(4);
        memory.get(p);
    }

    #[test]
    #[should_panic(expected = "a pointer is too far outside its block")]
    fn pointers_do_not_come_around() {
        let mut memory = Memory::new(TEXTS);
        memory.malloc(16).cast::<i32>().at(1i64 << 32);
    }

    #[test]
    #[should_panic(expected = "a block of memory is too large")]
    fn offsets_reach_all_of_a_block() {
        Memory::new(TEXTS).malloc(1 << 31);
    }

    #[test]
    #[should_panic(expected = "a block of memory is too large")]
    fn the_size_of_an_array_is_not_cut() {
        Memory::new(TEXTS).calloc(1 << 62, 8);
    }

    #[test]
    #[should_panic(expected = "after its function has ended")]
    fn variables_end_with_their_function() {
        let mut memory = Memory::new(TEXTS);
        let frame = memory.enter();
        let p = memory.local::<i32>(1);
        memory.leave(frame);
        memory.get(p);
    }

    #[test]
    #[should_panic(expected = "a string literal or a FILE is changed")]
    fn literals_stay_as_they_are() {
        Memory::new(TEXTS).set(c!(b"a"), 0);
    }

    #[test]
    fn numbers_are_written_as_c_writes_them() {
        assert_eq!(formatted(b"%5d|%-5d|%05d|%+.3d", &[42.into(), 42.into(), (-42).into(), 7.into()]), "   42|42   |-0042|+007");
        assert_eq!(formatted(b"%.0d|%x|%lx", &[0.into(), (-1).into(), (-1i64).into()]), "|ffffffff|ffffffffffffffff");
        assert_eq!(formatted(b"%g %g %g %G", &[0.0001.into(), 0.00001.into(), 123456789.0.into(), 1e-20.into()]), "0.0001 1e-05 1.23457e+08 1E-20");
        assert_eq!(formatted(b"%.2f %e %6.1f%%", &[2.675.into(), 0.0.into(), (-1.25).into()]), "2.67 0.000000e+00   -1.2%");
        assert_eq!(formatted(b"%*.*f|%c", &[8.into(), 2.into(), 3.14159.into(), 65.into()]), "    3.14|A");
    }

    #[test]
    fn sets_are_scanned() {
        let mut memory = Memory::new(TEXTS);
        let to = memory.malloc(20).cast::<i8>();
        let text = memory.new_text(b"]a-c;rest");
        let format = memory.new_text(b"%[]a-c-]");
        assert_eq!(memory.sscanf(text, format, &[to.into()]), 1);
        assert_eq!(memory.text(to), b"]a-c");
        let format = memory.new_text(b"%5[^;]");
        assert_eq!(memory.sscanf(text, format, &[to.into()]), 1);
        assert_eq!(memory.text(to), b"]a-c");
    }

    #[test]
    fn files_are_read_as_c_reads_them() {
        let mut memory = Memory::new(TEXTS);
        let path = std::env::temp_dir().join(format!("polyglot-memory-{}", std::process::id()));
        let name = memory.new_text(path.to_str().unwrap().as_bytes());
        let (w, r) = (memory.new_text(b"wb"), memory.new_text(b"rb"));
        let file = memory.fopen(name, w);
        memory.fputs(c!(b"ab"), file);
        assert_eq!(memory.fclose(file), 0);
        let file = memory.fopen(name, r);
        assert_eq!((memory.getc(file), memory.getc(file), memory.feof(file)), (97, 98, 0));
        assert_eq!((memory.getc(file), memory.feof(file)), (-1, 1));
        assert_eq!((memory.fseek(file, -1, 2), memory.ftell(file), memory.ungetc(-1, file)), (0, 1, -1));
        let to = memory.malloc(4);
        assert_eq!(memory.fread(to, 1, 4, file), 1);
        assert_eq!(memory.bytes(to, 2), b"b\0");
        memory.fclose(file);
        memory.remove(name);
        assert!(memory.fopen(name, r).is_null());
        assert_eq!(memory.get(memory.__errno_location()), 2);
    }
}
