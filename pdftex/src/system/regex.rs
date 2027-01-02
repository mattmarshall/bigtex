//! Regular expressions, for `\pdfmatch`.
//!
//! Extended regular expressions as POSIX defines them, for \pdfmatch. TeX Live
//! hands these to the C library's regcomp and regexec; the error messages and
//! the choices that POSIX leaves open are those of glibc. Everything works on
//! bytes, with the character classes of the C locale.
//!
//! POSIX asks for the leftmost match, the longest of those, and then for the
//! longest possible part of it for each piece of the pattern in turn. So the
//! matcher first works out where each piece can end (`ends`), and then goes
//! through the chosen match once to divide it up ([`divide`]).
//!
//! [`divide`]: crate::commands::DIVIDE

use std::collections::{BTreeMap, BTreeSet};

pub enum Pattern {
    /// One byte of the 256 flags.
    One(Box<[bool; 256]>),
    At(Anchor),
    Sequence(Vec<usize>),
    Either(Vec<usize>),
    Repeat(usize),
    Group(usize, usize),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Anchor {
    Start,
    End,
    WordStart,
    WordEnd,
    WordEdge,
    NotWordEdge,
}

pub struct Regex {
    /// Whether capital letters are the same as small ones.
    pub(crate) icase: bool,
    parts: Vec<Pattern>,
    pub(crate) root: usize,
}

/// What the C library says about patterns that it can't read.
mod regex_error {
    pub const PATTERN: &str = "Invalid regular expression";
    pub const COLLATION: &str = "Invalid collation character";
    pub const CLASS: &str = "Invalid character class name";
    pub const TRAILING: &str = "Trailing backslash";
    pub const BACK_REFERENCE: &str = "Invalid back reference";
    pub const BRACKET: &str = "Unmatched [, [^, [:, [., or [=";
    pub const PARENTHESIS: &str = "Unmatched ( or \\(";
    pub const BRACE: &str = "Unmatched \\{";
    pub const COUNT: &str = "Invalid content of \\{\\}";
    pub const RANGE: &str = "Invalid range end";
    pub const REPEAT: &str = "Invalid preceding regular expression";
    pub const SIZE: &str = "Regular expression too big";
    /// Not the C library's: it does match these.
    pub const NOT_BUILT: &str = "Back references are not built into this pdfTeX";
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

pub struct RegexParser<'a> {
    pub(crate) text: &'a [u8],
    pub(crate) at: usize,
    pub(crate) icase: bool,
    parts: Vec<Pattern>,
    pub(crate) groups: usize,
}

impl RegexParser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    /// A character of the pattern as it is compared with the text.
    pub(crate) fn fold(&self, byte: u8) -> u8 {
        if self.icase { byte.to_ascii_lowercase() } else { byte }
    }

    pub(crate) fn add(&mut self, part: Pattern) -> usize {
        self.parts.push(part);
        self.parts.len() - 1
    }

    pub(crate) fn one(&mut self, holds: impl Fn(u8) -> bool) -> usize {
        self.add(Pattern::One(Box::new(std::array::from_fn(|byte| holds(byte as u8)))))
    }

    fn alternatives(&mut self, inside: bool) -> Result<usize, &'static str> {
        let mut branches = vec![self.branch(inside)?];
        while self.peek() == Some(b'|') {
            self.at += 1;
            branches.push(self.branch(inside)?);
        }
        Ok(if branches.len() == 1 { branches[0] } else { self.add(Pattern::Either(branches)) })
    }

    fn branch(&mut self, inside: bool) -> Result<usize, &'static str> {
        let mut pieces = Vec::new();
        loop {
            match self.peek() {
                None | Some(b'|') => break,
                Some(b')') if inside => break,
                Some(byte) => pieces.push(self.piece(byte)?),
            }
        }
        Ok(self.add(Pattern::Sequence(pieces)))
    }

    fn piece(&mut self, byte: u8) -> Result<usize, &'static str> {
        self.at += 1;
        let mut piece = match byte {
            b'(' => {
                self.groups += 1;
                let group = self.groups;
                let body = self.alternatives(true)?;
                if self.peek() != Some(b')') {
                    return Err(regex_error::PARENTHESIS);
                }
                self.at += 1;
                self.add(Pattern::Group(group, body))
            }
            b'[' => self.bracket()?,
            b'.' => self.one(|byte| byte != 0),
            b'*' | b'+' | b'?' | b'{' => return Err(regex_error::REPEAT),
            // Nothing repeats an anchor: the * of ^* has nothing before it.
            b'^' => return Ok(self.add(Pattern::At(Anchor::Start))),
            b'$' => return Ok(self.add(Pattern::At(Anchor::End))),
            b'\\' => {
                let escaped = self.peek().ok_or(regex_error::TRAILING)?;
                self.at += 1;
                let place = match escaped {
                    b'`' => Anchor::Start,
                    b'\'' => Anchor::End,
                    b'<' => Anchor::WordStart,
                    b'>' => Anchor::WordEnd,
                    b'b' => Anchor::WordEdge,
                    b'B' => Anchor::NotWordEdge,
                    b'w' => return self.repeated_one(is_word),
                    b'W' => return self.repeated_one(|byte| !is_word(byte)),
                    b's' => return self.repeated_one(is_space),
                    b'S' => return self.repeated_one(|byte| !is_space(byte)),
                    b'1'..=b'9' if (escaped - b'0') as usize > self.groups => {
                        return Err(regex_error::BACK_REFERENCE)
                    }
                    b'1'..=b'9' => return Err(regex_error::NOT_BUILT),
                    _ => {
                        let escaped = self.fold(escaped);
                        return self.repeated_one(|byte| byte == escaped);
                    }
                };
                return Ok(self.add(Pattern::At(place)));
            }
            _ => {
                let byte = self.fold(byte);
                self.one(|other| other == byte)
            }
        };
        piece = self.repeated(piece)?;
        Ok(piece)
    }

    fn repeated_one(&mut self, holds: impl Fn(u8) -> bool) -> Result<usize, &'static str> {
        let piece = self.one(holds);
        self.repeated(piece)
    }

    pub(crate) fn repeated(&mut self, mut piece: usize) -> Result<usize, &'static str> {
        while let Some(sign) = self.peek() {
            let (least, most) = match sign {
                b'*' => (0, None),
                b'+' => (1, None),
                b'?' => (0, Some(1)),
                b'{' => {
                    self.at += 1;
                    self.counts()?
                }
                _ => break,
            };
            self.at += 1;
            // x{2,4} is xx(x(x)?)?, and x{2,} is xxx*. Only the very first x
            // may match nothing; another one that would is left out.
            let nothing = self.add(Pattern::Sequence(Vec::new()));
            let mut rest = match most {
                None => Some(self.add(Pattern::Repeat(piece))),
                Some(_) => None,
            };
            for already in (least..most.unwrap_or(least)).rev() {
                let longer = match rest {
                    None => piece,
                    Some(rest) => self.add(Pattern::Sequence(vec![piece, rest])),
                };
                let choices = if already == 0 { [longer, nothing] } else { [nothing, longer] };
                rest = Some(self.add(Pattern::Either(choices.to_vec())));
            }
            let mut all = vec![piece; least];
            all.extend(rest);
            piece = self.add(Pattern::Sequence(all));
        }
        Ok(piece)
    }

    /// The numbers of {2}, {2,}, {,4} or {2,4}, up to the closing brace.
    pub(crate) fn counts(&mut self) -> Result<(usize, Option<usize>), &'static str> {
        let wrong = |parser: &Self| {
            if parser.at >= parser.text.len() { regex_error::BRACE } else { regex_error::COUNT }
        };
        let first = self.count().map_err(|()| wrong(self))?;
        let (least, most) = match (first, self.peek()) {
            (Some(count), Some(b'}')) => (count, Some(count)),
            (_, Some(b',')) => {
                self.at += 1;
                (first.unwrap_or(0), self.count().map_err(|()| wrong(self))?)
            }
            _ => return Err(regex_error::COUNT),
        };
        if self.peek() != Some(b'}') || most.is_some_and(|most| least > most) {
            return Err(regex_error::COUNT);
        }
        if most.unwrap_or(least) > 0x7fff {
            return Err(regex_error::SIZE);
        }
        Ok((least, most))
    }

    pub(crate) fn count(&mut self) -> Result<Option<usize>, ()> {
        let from = self.at;
        while let Some(byte) = self.peek() {
            match byte {
                b'}' | b',' => {
                    let digits = std::str::from_utf8(&self.text[from..self.at]).unwrap_or("");
                    return Ok((from < self.at).then(|| digits.parse().unwrap_or(usize::MAX)));
                }
                b'0'..=b'9' => self.at += 1,
                _ => {
                    // The C library reads on to the end of the number.
                    while let Some(byte) = self.peek().filter(|byte| !b"},".contains(byte)) {
                        self.at += if byte == b'\\' { 2 } else { 1 };
                    }
                    return Err(());
                }
            }
        }
        Err(())
    }

    /// What follows a [.
    pub(crate) fn bracket(&mut self) -> Result<usize, &'static str> {
        let mut flags = [false; 256];
        let not = self.peek() == Some(b'^');
        if not {
            self.at += 1;
        }
        if self.peek().is_none() {
            return Err(regex_error::PATTERN);
        }
        let mut first = true;
        loop {
            let byte = self.peek().ok_or(regex_error::BRACKET)?;
            if byte == b']' && !first {
                self.at += 1;
                break;
            }
            first = false;
            if self.text[self.at..].starts_with(b"[:") {
                self.class(&mut flags)?;
                continue;
            }
            let low = self.element()?;
            let mut high = low;
            if self.peek() == Some(b'-') {
                match self.text.get(self.at + 1) {
                    None => return Err(regex_error::BRACKET),
                    Some(b']') => {}
                    Some(_) => {
                        self.at += 1;
                        if self.text[self.at..].starts_with(b"[:") {
                            return Err(regex_error::RANGE);
                        }
                        high = self.element()?;
                        if low > high {
                            return Err(regex_error::RANGE);
                        }
                    }
                }
            }
            flags[low as usize..=high as usize].fill(true);
        }
        let piece = self.one(|byte| flags[byte as usize] != not);
        Ok(piece)
    }

    /// One character of a bracket expression, which [.x.] and [=x=] can name.
    pub(crate) fn element(&mut self) -> Result<u8, &'static str> {
        let byte = self.peek().ok_or(regex_error::BRACKET)?;
        self.at += 1;
        match self.peek() {
            Some(kind @ (b'.' | b'=')) if byte == b'[' => {
                let name = self.name(kind)?;
                match name {
                    [byte] => {
                        let byte = *byte;
                        Ok(self.fold(byte))
                    }
                    _ => Err(regex_error::COLLATION),
                }
            }
            _ => Ok(self.fold(byte)),
        }
    }

    /// The name in [:name:], [.name.] or [=name=], from the first sign on.
    pub(crate) fn name(&mut self, kind: u8) -> Result<&[u8], &'static str> {
        let from = self.at + 1;
        let length = self.text[from..]
            .windows(2)
            .position(|pair| pair == [kind, b']'])
            .ok_or(regex_error::BRACKET)?;
        self.at = from + length + 2;
        Ok(&self.text[from..from + length])
    }

    pub(crate) fn class(&mut self, flags: &mut [bool; 256]) -> Result<(), &'static str> {
        self.at += 1;
        let holds: fn(u8) -> bool = match self.name(b':')? {
            b"alnum" => |byte| byte.is_ascii_alphanumeric(),
            b"alpha" => |byte| byte.is_ascii_alphabetic(),
            b"blank" => |byte| byte == b' ' || byte == b'\t',
            b"cntrl" => |byte| byte.is_ascii_control(),
            b"digit" => |byte| byte.is_ascii_digit(),
            b"graph" => |byte| byte.is_ascii_graphic(),
            b"lower" => |byte| byte.is_ascii_lowercase(),
            b"print" => |byte| byte.is_ascii_graphic() || byte == b' ',
            b"punct" => |byte| byte.is_ascii_punctuation(),
            b"space" => is_space,
            b"upper" => |byte| byte.is_ascii_uppercase(),
            b"xdigit" => |byte| byte.is_ascii_hexdigit(),
            _ => return Err(regex_error::CLASS),
        };
        let letters = self.icase && (holds(b'a') != holds(b'A'));
        for (byte, flag) in (0..=255u8).zip(flags.iter_mut()) {
            *flag |= holds(byte) || letters && byte.is_ascii_alphabetic();
        }
        Ok(())
    }
}

fn is_space(byte: u8) -> bool {
    byte == b' ' || (b'\t'..=b'\r').contains(&byte)
}

type Groups = Vec<Option<(usize, usize)>>;

pub struct Matcher<'a> {
    parts: &'a [Pattern],
    pub(crate) text: &'a [u8],
    pub(crate) known: BTreeMap<(usize, usize), Vec<usize>>,
}

impl Matcher<'_> {
    fn holds(&self, place: Anchor, at: usize) -> bool {
        let before = at > 0 && is_word(self.text[at - 1]);
        let after = at < self.text.len() && is_word(self.text[at]);
        match place {
            Anchor::Start => at == 0,
            Anchor::End => at == self.text.len(),
            Anchor::WordStart => !before && after,
            Anchor::WordEnd => before && !after,
            Anchor::WordEdge => before != after,
            Anchor::NotWordEdge => before == after,
        }
    }

    /// Where a part of the pattern can end if it begins `at`, in order.
    pub(crate) fn ends(&mut self, part: usize, at: usize) -> Vec<usize> {
        if let Some(ends) = self.known.get(&(part, at)) {
            return ends.clone();
        }
        let parts = self.parts;
        let ends: Vec<usize> = match &parts[part] {
            Pattern::One(flags) => {
                self.text.get(at).filter(|byte| flags[**byte as usize]).map(|_| at + 1).into_iter().collect()
            }
            Pattern::At(place) => self.holds(*place, at).then_some(at).into_iter().collect(),
            Pattern::Group(_, body) => self.ends(*body, at),
            Pattern::Sequence(pieces) => {
                let mut reached = vec![at];
                for piece in pieces {
                    reached = self.all_ends(*piece, &reached);
                }
                reached
            }
            Pattern::Either(branches) => {
                let mut reached = BTreeSet::new();
                for branch in branches {
                    reached.extend(self.ends(*branch, at));
                }
                reached.into_iter().collect()
            }
            Pattern::Repeat(body) => {
                let mut reached = BTreeSet::from([at]);
                let mut new = vec![at];
                while let Some(from) = new.pop() {
                    for end in self.ends(*body, from) {
                        if reached.insert(end) {
                            new.push(end);
                        }
                    }
                }
                reached.into_iter().collect()
            }
        };
        self.known.insert((part, at), ends.clone());
        ends
    }

    fn all_ends(&mut self, part: usize, starts: &[usize]) -> Vec<usize> {
        let mut reached = BTreeSet::new();
        for start in starts {
            reached.extend(self.ends(part, *start));
        }
        reached.into_iter().collect()
    }

    /// Says which group matched what, given that `part` matches from `at` to
    /// `end`.
    pub(crate) fn divide(&mut self, part: usize, at: usize, end: usize, groups: &mut Groups) {
        let parts = self.parts;
        match &parts[part] {
            Pattern::One(_) | Pattern::At(_) => {}
            Pattern::Group(number, body) => {
                self.divide(*body, at, end, groups);
                if let Some(group) = groups.get_mut(*number) {
                    *group = Some((at, end));
                }
            }
            Pattern::Sequence(pieces) => {
                // The places from which the pieces after each one reach `end`.
                let mut starts = vec![vec![at]];
                for piece in pieces {
                    let reached = self.all_ends(*piece, &starts[starts.len() - 1]);
                    starts.push(reached);
                }
                starts[pieces.len()] = vec![end];
                for index in (0..pieces.len()).rev() {
                    let mut good = std::mem::take(&mut starts[index]);
                    good.retain(|start| {
                        self.ends(pieces[index], *start).iter().any(|stop| starts[index + 1].contains(stop))
                    });
                    starts[index] = good;
                }
                let mut from = at;
                for (index, piece) in pieces.iter().enumerate() {
                    let ends = self.ends(*piece, from);
                    let stop = ends.into_iter().rev().find(|stop| starts[index + 1].contains(stop)).unwrap_or(end);
                    self.divide(*piece, from, stop, groups);
                    from = stop;
                }
            }
            Pattern::Either(branches) => {
                for branch in branches {
                    if self.ends(*branch, at).contains(&end) {
                        return self.divide(*branch, at, end, groups);
                    }
                }
            }
            Pattern::Repeat(body) => {
                let mut from = at;
                loop {
                    let ends = self.ends(*body, from);
                    let next = ends.into_iter().rev().find(|stop| {
                        (*stop > from || at == end) && self.ends(part, *stop).contains(&end)
                    });
                    let Some(stop) = next else { break };
                    self.divide(*body, from, stop, groups);
                    from = stop;
                    if from == end {
                        break;
                    }
                }
            }
        }
    }
}

impl Regex {
    pub fn new(text: &[u8], icase: bool) -> Result<Regex, &'static str> {
        let mut parser = RegexParser { text, at: 0, icase, parts: Vec::new(), groups: 0 };
        let root = parser.alternatives(false)?;
        Ok(Regex { icase, parts: parser.parts, root })
    }

    /// The match and its first groups, `count` of them in all.
    pub(crate) fn find(&self, text: &[u8], count: usize) -> Option<Groups> {
        let folded = if self.icase { text.to_ascii_lowercase() } else { text.to_vec() };
        let mut matcher = Matcher { parts: &self.parts, text: &folded, known: BTreeMap::new() };
        (0..=text.len()).find_map(|at| {
            let end = *matcher.ends(self.root, at).last()?;
            let mut groups = vec![None; count.max(1)];
            groups[0] = Some((at, end));
            matcher.divide(self.root, at, end, &mut groups);
            groups.truncate(count);
            Some(groups)
        })
    }
}
