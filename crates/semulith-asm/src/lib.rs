//! Programs as text: what every assembler of the project shares.
//!
//! An assembler reads a program twice. In the first pass it finds out how long each statement is, and so where each label stands. In the second one
//! every value is known, and it writes the bytes. That is the same for every processor, and so are values and most directives. It is here, and a
//! processor's crate adds its instructions as a [`Language`].
//!
//! What a text can have:
//!
//! - a label, `name:`, before a statement or alone; comments and several statements in a line, as the language has them;
//! - `.byte` with values, `.ascii` and `.asciz` with a text, `.space` with a number of zeros, `.balign` and `.org`, which fill with zeros, and
//!   `.equ name, value`; the names for longer values are the language's, because `.word` has four bytes for one processor and two for another;
//! - values made of numbers, characters, names and labels with `+`, `-` and `<<`, and the functions of the language;
//! - values that wait in a pool, for a language whose instructions ask for that with `=value`. The pool comes at `.ltorg`, and at the end.

use std::collections::BTreeMap;
use std::fmt;

/// What only one processor has.
pub trait Language {
    /// A comment begins with one of these, and goes on to the end of the line.
    const COMMENTS: &'static [&'static str];
    /// Between two statements of a line.
    const SEPARATOR: char;
    /// The directives for values, with their lengths in bytes, besides `.byte`.
    const VALUES: &'static [(&'static str, usize)];
    /// Whether an operand `=value` asks for a pool of words.
    const HAS_POOLS: bool = false;

    /// Whether this is the name of a register, in small letters. No label can be called like that.
    fn is_register(&self, name: &str) -> bool;

    /// How many bytes an instruction has. The word comes in small letters, and the operands without spaces.
    ///
    /// # Errors
    /// Why there is no such instruction.
    fn length(&self, word: &str, operands: &str) -> Outcome<usize>;

    /// The same for a processor on which that depends on more than the text: on the address, on the values that are known already, or on the
    /// instruction before. The first pass asks this once for each instruction, in their order.
    ///
    /// # Errors
    /// Why there is no such instruction.
    fn length_at(&self, line: &Line<'_>) -> Outcome<usize> {
        self.length(line.word, line.operands)
    }

    /// The bytes of an instruction, as many as [`Language::length`] said.
    ///
    /// # Errors
    /// Why this instruction cannot have these operands.
    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>>;

    /// The value of a function, as `lo8(x)`, if there is one of this name.
    fn function(&self, _name: &str, _value: u32) -> Option<u32> {
        None
    }
}

/// An answer, or the reason why there is none.
pub type Outcome<T> = Result<T, String>;

/// An instruction to be put into bytes.
#[derive(Clone, Copy, Debug)]
pub struct Line<'a> {
    /// Its name, in small letters.
    pub word: &'a str,
    /// What stands behind the name, without spaces.
    pub operands: &'a str,
    /// Its address.
    pub at: u32,
    /// Where the pool has the value that it asks for with `=value`.
    pub place: Option<u32>,
    values: &'a dyn Values,
}

impl Line<'_> {
    /// The value of a text.
    ///
    /// # Errors
    /// Why it has none.
    pub fn value(&self, text: &str) -> Outcome<u32> {
        self.values.of(text)
    }
}

trait Values: fmt::Debug {
    fn of(&self, text: &str) -> Outcome<u32>;
}

/// Why a text is no program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The line, from 1 on.
    pub line: usize,
    /// What is wrong there.
    pub why: String,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.why)
    }
}

impl std::error::Error for Refused {}

/// An assembled program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Where it belongs.
    pub base: u32,
    /// Its bytes.
    pub bytes: Vec<u8>,
    names: BTreeMap<String, u32>,
}

impl Program {
    /// The address of a label, or the value of a name.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<u32> {
        self.names.get(name).copied()
    }

    /// The program in halfwords.
    #[must_use]
    pub fn halfwords(&self) -> Vec<u16> {
        let pairs = self.bytes.chunks(2);
        pairs
            .map(|pair| u16::from_le_bytes([pair[0], *pair.get(1).unwrap_or(&0)]))
            .collect()
    }
}

/// Assemble `text` for the address `base`, a multiple of 4.
///
/// # Errors
/// The first line that is not understood, or that asks for what an instruction cannot do.
///
/// # Panics
/// If the language gives an instruction another length than it said, because then every label behind it is wrong.
pub fn assemble<L: Language + fmt::Debug>(
    language: L,
    base: u32,
    text: &str,
) -> Result<Program, Refused> {
    let mut made = Assembler {
        language,
        base,
        line: 0,
        length: 0,
        parts: Vec::new(),
        names: BTreeMap::new(),
        waiting: Vec::new(),
        pools: 0,
        places: BTreeMap::new(),
        uses: BTreeMap::new(),
    };
    for (line, content) in (1..).zip(text.lines()) {
        made.line = line;
        for statement in statements::<L>(content) {
            made.read(statement.trim())
                .map_err(|why| Refused { line, why })?;
        }
    }
    made.pool();
    let mut bytes = Vec::new();
    for (number, part) in made.parts.iter().enumerate() {
        let line = part.line;
        let emitted = made.emit(number, part, &mut bytes);
        emitted.map_err(|why| Refused { line, why })?;
    }
    Ok(Program {
        base,
        bytes,
        names: made.names,
    })
}

/// What a statement is once its length is known.
#[derive(Clone, Debug)]
enum What {
    /// An instruction with its operands, and how long it is.
    Instruction(String, String, usize),
    /// Values of so many bytes.
    Values(usize, Vec<String>),
    /// These bytes.
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug)]
struct Part {
    line: usize,
    what: What,
}

#[derive(Debug)]
struct Assembler<L> {
    language: L,
    base: u32,
    line: usize,
    length: u32,
    parts: Vec<Part>,
    names: BTreeMap<String, u32>,
    /// The values that wait for the next pool, and for each value and pool the place.
    waiting: Vec<String>,
    pools: u32,
    places: BTreeMap<(u32, String), u32>,
    /// The pool that an instruction uses, by the number of its part.
    uses: BTreeMap<usize, (u32, String)>,
}

impl<L: Language + fmt::Debug> Assembler<L> {
    fn put(&mut self, what: What, length: usize) {
        self.length += length as u32;
        self.parts.push(Part {
            line: self.line,
            what,
        });
    }

    fn fill(&mut self, length: u32) {
        self.put(What::Bytes(vec![0; length as usize]), length as usize);
    }

    fn is_name(&self, text: &str) -> bool {
        let is_part = |c: char| c.is_ascii_alphanumeric() || c == '_';
        text.chars().all(is_part)
            && text.starts_with(|c: char| !c.is_ascii_digit())
            && !self.language.is_register(&text.to_lowercase())
    }

    fn name(&mut self, name: &str, value: u32) -> Outcome<()> {
        if !self.is_name(name) {
            return Err(format!("`{name}` is no name"));
        }
        match self.names.insert(name.into(), value) {
            None => Ok(()),
            Some(_) => Err(format!("`{name}` is there twice")),
        }
    }

    /// Without the spaces, and with the names of registers in small letters.
    fn compact(&self, text: &str) -> String {
        let mut made = String::new();
        let mut quoted = false;
        for c in text.chars() {
            quoted ^= c == '\'';
            if quoted || !c.is_whitespace() {
                made.push(c);
            }
        }
        let words = made.split_inclusive(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        words
            .map(|word| {
                let small = word.to_lowercase();
                let name = small.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
                if self.language.is_register(name) {
                    small
                } else {
                    word.into()
                }
            })
            .collect()
    }

    /// Put the values that wait into the program.
    fn pool(&mut self) {
        let values = std::mem::take(&mut self.waiting);
        if !values.is_empty() {
            self.fill(self.length.wrapping_neg() % 4);
            for value in values {
                let place = self.base + self.length;
                self.places.insert((self.pools, value.clone()), place);
                self.put(What::Values(4, vec![value]), 4);
            }
        }
        self.pools += 1;
    }

    /// The first pass: how long is each statement, and where is each label?
    fn read(&mut self, statement: &str) -> Outcome<()> {
        if let Some((label, rest)) = statement.split_once(':') {
            if self.is_name(label.trim()) {
                self.name(label.trim(), self.base + self.length)?;
                return self.read(rest.trim());
            }
        }
        let (word, rest) = statement
            .split_once(char::is_whitespace)
            .unwrap_or((statement, ""));
        if word.is_empty() {
            return Ok(());
        }
        if let Some(directive) = word.strip_prefix('.') {
            return self.directive(directive, rest.trim());
        }
        let (word, operands) = (word.to_lowercase(), self.compact(rest));
        let length = self.language.length_at(&Line {
            word: &word,
            operands: &operands,
            at: self.base + self.length,
            place: None,
            values: self,
        })?;
        if let Some((_, value)) = operands.split_once('=').filter(|_| L::HAS_POOLS) {
            if !self.waiting.iter().any(|v| v == value) {
                self.waiting.push(value.into());
            }
            let place = (self.pools, value.into());
            self.uses.insert(self.parts.len(), place);
        }
        self.put(What::Instruction(word, operands, length), length);
        Ok(())
    }

    fn directive(&mut self, name: &str, rest: &str) -> Outcome<()> {
        match name {
            "ltorg" if L::HAS_POOLS => self.pool(),
            "ascii" | "asciz" => {
                let text = rest.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
                let text = text.ok_or("a text stands between two quotation marks")?;
                let mut bytes = characters(text)?;
                bytes.extend((name == "asciz").then_some(0));
                let length = bytes.len();
                self.put(What::Bytes(bytes), length);
            }
            "equ" => {
                let (name, value) = rest.split_once(',').ok_or("`.equ name, value`")?;
                let value = self.of(&self.compact(value))?;
                self.name(name.trim(), value)?;
            }
            "space" | "balign" | "org" => {
                // Zeros are what other assemblers fill with if they are told to.
                let place = self.compact(rest);
                let value = self.of(place.strip_suffix(",0").unwrap_or(&place))?;
                let missing = match name {
                    "space" => value,
                    "balign" if value.is_power_of_two() => self.length.wrapping_neg() % value,
                    "org" if value >= self.length => value - self.length,
                    _ => return Err(format!("`.{name} {rest}` is not possible here")),
                };
                self.fill(missing);
            }
            _ => {
                let sizes = [("byte", 1)];
                let mut sizes = sizes.iter().chain(L::VALUES);
                let size = sizes.find(|(directive, _)| *directive == name);
                let (_, size) = size.ok_or_else(|| format!("no directive `.{name}`"))?;
                let values = self.compact(rest);
                let values: Vec<_> = pieces(&values, ',').into_iter().map(String::from).collect();
                let length = size * values.len();
                self.put(What::Values(*size, values), length);
            }
        }
        Ok(())
    }

    /// The second pass, in which every label has its address.
    fn emit(&self, number: usize, part: &Part, bytes: &mut Vec<u8>) -> Outcome<()> {
        match &part.what {
            What::Bytes(these) => bytes.extend(these),
            What::Values(size, values) => {
                for value in values {
                    let value = self.of(value)?;
                    let bits = 8 * *size as u32;
                    if bits < 32 && value >> bits != 0 && !value >> (bits - 1) != 0 {
                        return Err(format!("{value:#x} has more than {bits} bits"));
                    }
                    bytes.extend(&value.to_le_bytes()[..*size]);
                }
            }
            What::Instruction(word, operands, length) => {
                let these = self.language.encode(&Line {
                    word,
                    operands,
                    at: self.base + bytes.len() as u32,
                    place: self.uses.get(&number).map(|place| self.places[place]),
                    values: self,
                })?;
                assert_eq!(these.len(), *length, "{word} {operands}");
                bytes.extend(these);
            }
        }
        Ok(())
    }

    fn atom(&self, text: &str) -> Outcome<u32> {
        if let Some(value) = self.names.get(text) {
            return Ok(*value);
        }
        if let Some((name, inner)) = text.strip_suffix(')').and_then(|t| t.split_once('(')) {
            let value = self.of(inner)?;
            if name.is_empty() {
                return Ok(value);
            }
            let found = self.language.function(name, value);
            return found.ok_or_else(|| format!("no function `{name}`"));
        }
        let digits = text.replace('_', "");
        let number = digits
            .strip_prefix("0x")
            .map(|hex| u32::from_str_radix(hex, 16))
            .or_else(|| digits.strip_prefix("0b").map(|b| u32::from_str_radix(b, 2)))
            .unwrap_or_else(|| digits.parse())
            .ok()
            .filter(|_| text.starts_with(|c: char| c.is_ascii_digit()));
        let letter = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\''));
        match (number, letter.map(characters)) {
            (Some(number), _) => Ok(number),
            (_, Some(Ok(letter))) if letter.len() == 1 => Ok(letter[0].into()),
            _ => Err(format!("`{text}` is no value")),
        }
    }
}

impl<L: Language + fmt::Debug> Values for Assembler<L> {
    /// A sum of numbers, characters, names and functions.
    fn of(&self, text: &str) -> Outcome<u32> {
        let mut sum = 0_u32;
        let mut rest = text;
        let mut is_minus = false;
        if let Some(positive) = rest.strip_prefix('-') {
            (rest, is_minus) = (positive, true);
        }
        loop {
            let end = outside(rest).find(|(at, c)| *at > 0 && matches!(c, '+' | '-'));
            let (term, next) = end.map_or((rest, None), |(at, c)| (&rest[..at], Some((at, c))));
            let (atom, shifts) = shifted(term);
            let mut product = self.atom(atom)?;
            for by in shifts {
                product = product.checked_shl(self.atom(by)?).unwrap_or(0);
            }
            sum = if is_minus {
                sum.wrapping_sub(product)
            } else {
                sum.wrapping_add(product)
            };
            let Some((at, sign)) = next else {
                return Ok(sum);
            };
            (rest, is_minus) = (&rest[at + 1..], sign == '-');
        }
    }
}

/// The number behind the letter of a register's name, if it is one of so many: `r7` is 7.
#[must_use]
pub fn numbered(name: &str, letter: char, count: u32) -> Option<u32> {
    let digits = name.strip_prefix(letter)?;
    let is_number = digits.bytes().all(|c| c.is_ascii_digit());
    let is_short = digits == "0" || !digits.starts_with('0');
    let number = digits.parse().ok().filter(|_| is_number && is_short);
    number.filter(|number| *number < count)
}

/// The characters of a text that stand in no brackets of any kind and in no quotation marks.
pub fn outside(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    scan(text, true)
}

/// The characters that stand in no quotation marks and, if brackets count, in none of these.
fn scan(text: &str, brackets_count: bool) -> impl Iterator<Item = (usize, char)> + '_ {
    let (mut depth, mut quote, mut before) = (0_i32, None, ' ');
    text.char_indices().filter(move |(_, c)| {
        let is_escaped = before == '\\';
        before = if is_escaped { ' ' } else { *c };
        match (quote, c) {
            (Some(mark), c) => {
                if *c == mark && !is_escaped {
                    quote = None;
                }
                false
            }
            (None, '"' | '\'') => {
                quote = Some(*c);
                false
            }
            (None, '(' | '{') if brackets_count => {
                depth += 1;
                false
            }
            (None, ')' | '}') if brackets_count => {
                depth -= 1;
                false
            }
            _ => depth == 0,
        }
    })
}

/// The pieces of a text between marks that stand in no brackets. An empty text has none.
#[must_use]
pub fn pieces(text: &str, mark: char) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    for (at, _) in outside(text).filter(|(_, c)| *c == mark) {
        found.push(&text[start..at]);
        start = at + mark.len_utf8();
    }
    if !text.is_empty() {
        found.push(&text[start..]);
    }
    found
}

/// What stands before the first `<<`, and what stands behind each.
fn shifted(term: &str) -> (&str, Vec<&str>) {
    let mut found = Vec::new();
    let mut start = 0;
    for (at, _) in outside(term).filter(|(_, c)| *c == '<') {
        if at >= start && term[at..].starts_with("<<") {
            found.push(&term[start..at]);
            start = at + 2;
        }
    }
    found.push(&term[start..]);
    (found.remove(0), found)
}

/// The bytes of a text between quotation marks.
fn characters(text: &str) -> Outcome<Vec<u8>> {
    let mut made = Vec::new();
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        made.push(match byte {
            b'\\' => match bytes.next() {
                Some(b'n') => b'\n',
                Some(b'r') => b'\r',
                Some(b't') => b'\t',
                Some(b'0') => 0,
                Some(byte @ (b'\\' | b'"' | b'\'')) => byte,
                _ => return Err("no such character after `\\`".into()),
            },
            byte => byte,
        });
    }
    Ok(made)
}

/// The statements of a line, without its comment.
fn statements<L: Language>(line: &str) -> Vec<&str> {
    let is_comment = |at: usize| L::COMMENTS.iter().any(|mark| line[at..].starts_with(mark));
    let end = scan(line, false).find(|(at, _)| is_comment(*at));
    let line = end.map_or(line, |(at, _)| &line[..at]);
    let mut found = Vec::new();
    let mut start = 0;
    for (at, _) in scan(line, false).filter(|(_, c)| *c == L::SEPARATOR) {
        found.push(&line[start..at]);
        start = at + L::SEPARATOR.len_utf8();
    }
    found.push(&line[start..]);
    found
}

#[cfg(test)]
mod tests;
