//! Programs as text: an assembler and its inverse, both from the instruction table.
//!
//! The definition gives each encoding with its syntax and its diagram ([`crate::definition::PATTERNS`]). [`assemble`] looks for the row whose
//! syntax a line has, and puts what stands at the places of the names into the diagram's fields. [`text_of`] goes the other way. So neither
//! knows an instruction that the processor does not have, and a new row is known to both.
//!
//! The text is that of the usual assemblers, in the unified syntax, so that one of them can check this one. What it can have:
//!
//! - a label, `name:`, before an instruction or alone; a comment after `@` or `//`; several statements in a line, with `;` between them;
//! - `ldr r0, =value`, which puts the value into a pool. The pool comes at `.ltorg`, and at the end;
//! - `.word`, `.hword` and `.byte` with values, `.ascii` and `.asciz` with a text, `.space` with a number of zeros, `.balign` and `.org`, which
//!   fill with zeros, and `.equ name, value`;
//! - values made of numbers, characters, names and labels with `+`, `-` and `<<`. The address of a function is `name+1`, as a branch wants it.

use crate::decode::{self, NONE, WIDE};
use crate::definition::PATTERNS;
use std::collections::BTreeMap;
use std::fmt;

/// The conditions, by their number (§A6.3), and other names for two of them.
pub(crate) const CONDITIONS: [&str; 14] = [
    "eq", "ne", "cs", "cc", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le",
];
const SAME: [(&str, &str); 2] = [("hs", "cs"), ("lo", "cc")];
/// The special registers (§B4.2.3).
const SPECIAL: [(&str, u32); 11] = [
    ("apsr", 0),
    ("iapsr", 1),
    ("eapsr", 2),
    ("xpsr", 3),
    ("ipsr", 5),
    ("epsr", 6),
    ("iepsr", 7),
    ("msp", 8),
    ("psp", 9),
    ("primask", 16),
    ("control", 20),
];
/// The registers with a name of their own.
const NAMED: [(&str, u32); 3] = [("sp", 13), ("lr", 14), ("pc", 15)];
/// The whole system, the only kind of barrier.
const SY: u32 = 15;
/// A load from near the program, by its label.
const FROM_LABEL: &str = "Rt,PC+imm8*4";

/// A shift to the right by 32 has the number 0 (§A6.7.8, §A6.7.37). One by 0 has no form.
const BY_32: [&str; 2] = ["LSRS", "ASRS"];

/// Why a text is no program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The line, from 1 on.
    pub line: usize,
    /// What is wrong with it.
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
pub fn assemble(base: u32, text: &str) -> Result<Program, Refused> {
    let mut made = Assembler {
        base,
        ..Assembler::default()
    };
    for (line, content) in (1..).zip(text.lines()) {
        made.line = line;
        for statement in statements(content) {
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
    /// The rows that its mnemonic has, with its operands.
    Instruction(String, String),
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

#[derive(Default)]
struct Assembler {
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

type Outcome<T> = Result<T, String>;

impl Assembler {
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

    fn name(&mut self, name: &str, value: u32) -> Outcome<()> {
        if !is_name(name) {
            return Err(format!("`{name}` is no name"));
        }
        match self.names.insert(name.into(), value) {
            None => Ok(()),
            Some(_) => Err(format!("`{name}` is there twice")),
        }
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
            if is_name(label.trim()) {
                self.name(label.trim(), self.base + self.length)?;
                return self.read(rest.trim());
            }
        }
        let (word, rest) = statement
            .split_once(char::is_whitespace)
            .unwrap_or((statement, ""));
        let rest = rest.trim();
        if word.is_empty() {
            return Ok(());
        }
        let Some(directive) = word.strip_prefix('.') else {
            let word = word.to_lowercase();
            let row = rows(&word).next();
            let row = row.ok_or_else(|| format!("no instruction `{word}`"))?;
            let operands = compact(rest);
            if let Some((_, value)) = operands.split_once('=') {
                if !self.waiting.iter().any(|v| v == value) {
                    self.waiting.push(value.into());
                }
                let place = (self.pools, value.into());
                self.uses.insert(self.parts.len(), place);
            }
            self.put(What::Instruction(word, operands), length_of(row));
            return Ok(());
        };
        let size = match directive {
            "word" => 4,
            "hword" => 2,
            "byte" => 1,
            "ltorg" => {
                self.pool();
                return Ok(());
            }
            "ascii" | "asciz" => {
                let text = rest.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
                let text = text.ok_or("a text stands between two quotation marks")?;
                let mut bytes = characters(text)?;
                bytes.extend((directive == "asciz").then_some(0));
                let length = bytes.len();
                self.put(What::Bytes(bytes), length);
                return Ok(());
            }
            "equ" => {
                let (name, value) = rest.split_once(',').ok_or("`.equ name, value`")?;
                let value = self.value(&compact(value))?;
                return self.name(name.trim(), value);
            }
            "space" | "balign" | "org" => {
                // Zeros are what other assemblers fill with if they are told to.
                let rest = compact(rest);
                let value = self.value(rest.strip_suffix(",0").unwrap_or(&rest))?;
                let missing = match directive {
                    "space" => value,
                    "balign" if value.is_power_of_two() => self.length.wrapping_neg() % value,
                    "org" if value >= self.length => value - self.length,
                    _ => return Err(format!("`{statement}` is not possible here")),
                };
                self.fill(missing);
                return Ok(());
            }
            _ => return Err(format!("no directive `{word}`")),
        };
        let values: Vec<_> = compact(rest).split(',').map(String::from).collect();
        let length = size * values.len();
        self.put(What::Values(size, values), length);
        Ok(())
    }

    /// The second pass, in which every label has its address.
    fn emit(&self, number: usize, part: &Part, bytes: &mut Vec<u8>) -> Outcome<()> {
        match &part.what {
            What::Bytes(these) => bytes.extend(these),
            What::Values(size, values) => {
                for value in values {
                    let value = self.value(value)?;
                    let bits = 8 * *size as u32;
                    if bits < 32 && value >> bits != 0 && !value >> (bits - 1) != 0 {
                        return Err(format!("{value:#x} has more than {bits} bits"));
                    }
                    bytes.extend(&value.to_le_bytes()[..*size]);
                }
            }
            What::Instruction(word, operands) => {
                let at = self.base + bytes.len() as u32;
                let place = self.uses.get(&number).map(|place| self.places[place]);
                let mut why = String::new();
                for row in rows(word) {
                    let mut fields = Fields::new(self, at, place);
                    match fields.take(row, word, operands) {
                        Ok(()) => {
                            let op = fields.place(row);
                            if length_of(row) == 4 {
                                bytes.extend(&(op >> 16).to_le_bytes()[..2]);
                            }
                            bytes.extend(&op.to_le_bytes()[..2]);
                            return Ok(());
                        }
                        // The reason that came furthest is the most useful one, and a value's is better than a form's.
                        Err(reason) if why.is_empty() || !reason.is_empty() => why = reason,
                        Err(_) => {}
                    }
                }
                if why.is_empty() {
                    why = format!("`{word}` does not take `{operands}`");
                }
                return Err(why);
            }
        }
        Ok(())
    }

    /// A sum of numbers, characters and names.
    fn value(&self, text: &str) -> Outcome<u32> {
        let mut sum = 0_u32;
        let mut rest = text;
        let mut is_minus = false;
        if let Some(positive) = rest.strip_prefix('-') {
            (rest, is_minus) = (positive, true);
        }
        loop {
            let end = rest
                .char_indices()
                .skip(1)
                .find(|(at, c)| matches!(c, '+' | '-') && !(rest.starts_with('\'') && *at < 3));
            let (term, next) = end.map_or((rest, None), |(at, c)| (&rest[..at], Some((at, c))));
            let mut product = 0;
            for (n, atom) in term.split("<<").enumerate() {
                let atom = self.atom(atom)?;
                product = if n == 0 {
                    atom
                } else {
                    product.checked_shl(atom).unwrap_or(0)
                };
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

    fn atom(&self, text: &str) -> Outcome<u32> {
        if let Some(value) = self.names.get(text) {
            return Ok(*value);
        }
        let digits = text.replace('_', "");
        let number = digits
            .strip_prefix("0x")
            .map(|hex| u32::from_str_radix(hex, 16))
            .or_else(|| digits.strip_prefix("0b").map(|b| u32::from_str_radix(b, 2)))
            .unwrap_or_else(|| digits.parse());
        let letter = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\''));
        match (number, letter.map(characters)) {
            (Ok(number), _) => Ok(number),
            (_, Some(Ok(letter))) if letter.len() == 1 => Ok(letter[0].into()),
            _ => Err(format!("`{text}` is no value")),
        }
    }
}

/// What the operands of an instruction say, for each field of its diagram.
struct Fields<'a> {
    program: &'a Assembler,
    at: u32,
    /// Where the pool has the value that the instruction loads.
    place: Option<u32>,
    values: BTreeMap<&'static str, u32>,
}

impl<'a> Fields<'a> {
    fn new(program: &'a Assembler, at: u32, place: Option<u32>) -> Self {
        Self {
            program,
            at,
            place,
            values: BTreeMap::new(),
        }
    }

    /// Whether `operands` have the form of the row. The reason is empty if they have another one.
    fn take(&mut self, row: usize, word: &str, operands: &str) -> Outcome<()> {
        let (mnemonic, form) = syntax_of(row);
        if mnemonic == "Bcond" {
            let name = &word[1..];
            let name = SAME.iter().find(|(n, _)| *n == name).map_or(name, |s| s.1);
            let number = CONDITIONS.iter().position(|c| *c == name);
            self.values.insert("cond", number.unwrap_or(0) as u32);
        }
        if mnemonic == "CPSIE/CPSID" {
            self.values.insert("im", (word == "cpsid").into());
        }
        if form == "#option" && matches!(operands, "" | "sy") {
            self.values.insert("option", SY);
            return Ok(());
        }
        let form = if form.starts_with("Rt,[PC") && !operands.contains('[') {
            FROM_LABEL
        } else {
            form
        };
        let (these, wanted) = (pieces(operands), pieces(form));
        if these.len() != wanted.len() {
            return Err(String::new());
        }
        for (this, wanted) in these.iter().zip(&wanted) {
            self.piece(row, this, wanted)?;
        }
        self.agree(row, operands)
    }

    /// What the forms do not say: whether a list and its base go together.
    fn agree(&self, row: usize, operands: &str) -> Outcome<()> {
        let (word, form) = syntax_of(row);
        let is_back = operands.contains('!');
        if let Some(list) = self.values.get("list").filter(|_| form.starts_with("Rn!")) {
            let is_listed = list >> self.values["Rn"] & 1 != 0;
            if word == "LDM" && is_listed == is_back || word == "STM" && !is_back {
                return Err("`!` stands where the base is not loaded, and only there".into());
            }
        }
        Ok(())
    }

    fn piece(&mut self, row: usize, this: &str, wanted: &'static str) -> Outcome<()> {
        let other = || Err(String::new());
        for (sign, is_first) in [('[', true), (']', false)] {
            let strip = |text: &'_ str| {
                if is_first {
                    text.strip_prefix(sign).map(str::len)
                } else {
                    text.strip_suffix(sign).map(str::len)
                }
            };
            if strip(this).is_some() != strip(wanted).is_some() {
                return other();
            }
        }
        let this = this.trim_matches(['[', ']']);
        let wanted = wanted.trim_matches(['[', ']']);
        if let Some(list) = this.strip_prefix('{') {
            return self.list(list.trim_end_matches('}'), wanted);
        }
        if wanted == "label" || wanted.starts_with("PC+") {
            return self.label(row, this, wanted);
        }
        if let Some(wanted) = wanted.strip_prefix('#') {
            let Some(this) = this.strip_prefix('#') else {
                return other();
            };
            return self.number(row, this, wanted);
        }
        if wanted == "SYSm" {
            let number = SPECIAL.iter().find(|(name, _)| *name == this);
            let (_, number) = number.ok_or_else(|| format!("no special register `{this}`"))?;
            self.values.insert("SYSm", *number);
            return Ok(());
        }
        if wanted == "i" {
            return if this == "i" { Ok(()) } else { other() };
        }
        let Some(register) = register(this.trim_end_matches('!')) else {
            return other();
        };
        match wanted.trim_end_matches('!') {
            "SP" if register == 13 => Ok(()),
            "PC" if register == 15 => Ok(()),
            "SP" | "PC" => other(),
            field => {
                let wide = width(row, field) == 4 || high_bit(row).is_some();
                let same = self.values.insert(field, register);
                if register > 7 && !wide || same.is_some_and(|same| same != register) {
                    return other();
                }
                Ok(())
            }
        }
    }

    /// `{r0-r3,lr}`: the registers that the list can have, and LR or PC if the instruction has a bit for it.
    fn list(&mut self, text: &str, wanted: &str) -> Outcome<()> {
        let mut list = 0;
        for piece in text.split(',') {
            let (first, last) = piece.split_once('-').unwrap_or((piece, piece));
            match (register(first), register(last)) {
                (Some(first), Some(last)) if first <= last && last < 8 => {
                    list |= (2 << last) - (1 << first);
                }
                (Some(14), Some(14)) if wanted.contains("LR") => list |= 1 << 8,
                (Some(15), Some(15)) if wanted.contains("PC") => list |= 1 << 8,
                _ => return Err(format!("`{piece}` cannot be in this list")),
            }
        }
        self.values.insert("list", list & 0xFF);
        self.values.insert("M", list >> 8);
        self.values.insert("P", list >> 8);
        Ok(())
    }

    /// A number that a field holds as it is, or a multiple of 2 or 4 of it.
    fn number(&mut self, row: usize, this: &str, wanted: &'static str) -> Outcome<()> {
        if wanted == "0" {
            return match self.program.value(this)? {
                0 => Ok(()),
                _ => Err("only 0 can stand here".into()),
            };
        }
        let value = self.program.value(this)?;
        let (field, step) = wanted.split_once('*').unwrap_or((wanted, "1"));
        let step: u32 = step.parse().unwrap_or(1);
        // The number of UDF.W is in two fields.
        if field == "imm5" && BY_32.contains(&syntax_of(row).0) {
            if !(1..=32).contains(&value) {
                return Err(format!("{} is not between 1 and 32", value as i32));
            }
            self.values.insert("imm5", value % 32);
            return Ok(());
        }
        let bits = if field == "imm16" {
            16
        } else {
            width(row, field)
        };
        if value % step != 0 || (value / step) >> bits != 0 {
            let most = ((1 << bits) - 1) * step;
            return Err(format!(
                "{} is not one of the multiples of {step} up to {most}",
                value as i32
            ));
        }
        if field == "imm16" {
            self.values.insert("imm4", value >> 12);
            self.values.insert("imm12", value & 0xFFF);
        } else {
            self.values.insert(field, value / step);
        }
        Ok(())
    }

    /// Where a branch goes, or what is loaded from near the program.
    fn label(&mut self, row: usize, this: &str, wanted: &'static str) -> Outcome<()> {
        let target = match self.place {
            Some(place) if this.starts_with('=') => place,
            _ => self.program.value(this)?,
        };
        let pc = self.at.wrapping_add(4);
        if wanted != "label" {
            let offset = target.wrapping_sub(pc & !3);
            if offset % 4 != 0 || offset > 1020 {
                return Err(format!("{target:#x} is no word up to 1020 bytes behind"));
            }
            self.values.insert("imm8", offset / 4);
            return Ok(());
        }
        let offset = target.wrapping_sub(pc) as i32;
        let is_long = length_of(row) == 4;
        let bits = if is_long {
            24
        } else {
            width(row, "imm8").max(width(row, "imm11"))
        };
        let reach = 1_i32 << bits;
        if offset % 2 != 0 || !(-reach..reach).contains(&offset) {
            return Err(format!("{target:#x} is out of reach"));
        }
        let half = (offset >> 1) as u32;
        if !is_long {
            let field = if bits == 8 { "imm8" } else { "imm11" };
            self.values.insert(field, half & ((1 << bits) - 1));
            return Ok(());
        }
        let sign = half >> 23 & 1;
        for (field, value) in [
            ("S", sign),
            ("J1", (half >> 22 & 1) ^ sign ^ 1),
            ("J2", (half >> 21 & 1) ^ sign ^ 1),
            ("imm10", half >> 11 & 0x3FF),
            ("imm11", half & 0x7FF),
        ] {
            self.values.insert(field, value);
        }
        Ok(())
    }

    /// The instruction with these fields.
    fn place(&self, row: usize) -> u32 {
        let mut op = 0_u32;
        let high = high_bit(row);
        for (name, bits, value) in diagram(row) {
            let value = match (name, high) {
                ("", _) => value,
                (name, Some((high, register))) if name == high => self.values[register] >> 3,
                (name, _) => self.values.get(name).copied().unwrap_or(0),
            };
            op = op << bits | value & ((1 << bits) - 1);
        }
        op
    }
}

/// The instruction `op` at the address `at` as text: 16 bits, or 32 if [`decode::is_wide`] says so of its first half. `None` if there is
/// no such instruction, or if a bit is not what the manual says it should be.
#[must_use]
pub fn text_of(op: u32, at: u32) -> Option<String> {
    let first = if op >> 16 == 0 { op } else { op >> 16 };
    let row = match decode::table()[first as usize & 0xFFFF] {
        NONE => return None,
        WIDE => decode::wide(op),
        row => row,
    };
    let row = (row != NONE).then_some(usize::from(row))?;
    let mut fields = BTreeMap::new();
    let mut left = 8 * length_of(row) as u32;
    for (name, bits, value) in diagram(row) {
        left -= bits;
        let field = op >> left & ((1 << bits) - 1);
        if name.is_empty() && field != value {
            return None;
        }
        fields.insert(name, field);
    }
    if let Some((high, register)) = high_bit(row) {
        let whole = fields[register] | fields[high] << 3;
        fields.insert(register, whole);
    }
    let (mnemonic, form) = syntax_of(row);
    let word = match mnemonic {
        "Bcond" => format!("b{}", CONDITIONS.get(fields["cond"] as usize)?),
        "CPSIE/CPSID" => ["cpsie", "cpsid"][fields["im"] as usize].into(),
        other => other.to_lowercase(),
    };
    let form = if form.starts_with("Rt,[PC") {
        FROM_LABEL
    } else {
        form
    };
    let pc = at.wrapping_add(4);
    let mut said = Vec::new();
    for wanted in pieces(form) {
        let inner = wanted.trim_matches(['[', ']', '!']);
        let inner_text = match inner {
            "label" => format!("{:#x}", pc.wrapping_add(distance(&fields, length_of(row)))),
            "SYSm" => {
                let name = SPECIAL.iter().find(|(_, n)| *n == fields["SYSm"])?;
                name.0.into()
            }
            "#imm16" => format!("#{}", fields["imm4"] << 12 | fields["imm12"]),
            "SP" | "PC" | "i" | "#0" => inner.to_lowercase(),
            _ if inner.starts_with("PC+") => {
                format!("{:#x}", (pc & !3).wrapping_add(fields["imm8"] * 4))
            }
            _ if inner.starts_with('{') => list_text(&fields)?,
            "#imm5" if BY_32.contains(&mnemonic) && fields["imm5"] == 0 => "#32".into(),
            _ if inner.starts_with('#') => {
                let (field, step) = inner[1..].split_once('*').unwrap_or((&inner[1..], "1"));
                format!("#{}", fields[field] * step.parse::<u32>().unwrap_or(1))
            }
            field => name_of(fields[field]),
        };
        let mut piece = wanted.replace(inner, &inner_text);
        if mnemonic == "LDM" && fields["list"] >> fields["Rn"] & 1 != 0 {
            piece = piece.replace('!', "");
        }
        said.push(piece);
    }
    Some(format!("{word} {}", said.join(", ")).trim_end().into())
}

/// How far a branch goes from what R15 reads as.
fn distance(fields: &BTreeMap<&str, u32>, length: usize) -> u32 {
    let extended = |value: u32, bits: u32| ((value << (32 - bits)) as i32 >> (32 - bits)) as u32;
    if length == 2 {
        let short = fields.get("imm8").map(|imm8| extended(*imm8, 8));
        return short.unwrap_or_else(|| extended(fields["imm11"], 11)) << 1;
    }
    let sign = fields["S"];
    let other = |bit: &str| (fields[bit] ^ sign ^ 1) & 1;
    let high = sign << 23 | other("J1") << 22 | other("J2") << 21;
    extended(high | fields["imm10"] << 11 | fields["imm11"], 24) << 1
}

/// A list of registers, or none if it is empty.
fn list_text(fields: &BTreeMap<&str, u32>) -> Option<String> {
    let mut names: Vec<_> = (0..8)
        .filter(|n| fields["list"] >> n & 1 != 0)
        .map(name_of)
        .collect();
    for (bit, name) in [("M", "lr"), ("P", "pc")] {
        names.extend((fields.get(bit) == Some(&1)).then(|| name.into()));
    }
    (!names.is_empty()).then(|| format!("{{{}}}", names.join(", ")))
}

fn name_of(register: u32) -> String {
    let named = NAMED.iter().find(|(_, n)| *n == register);
    named.map_or_else(|| format!("r{register}"), |(name, _)| (*name).into())
}

/// The number of a register, by its name in small letters.
fn register(name: &str) -> Option<u32> {
    let named = NAMED.iter().find(|(n, _)| *n == name).map(|(_, n)| *n);
    let numbered = || name.strip_prefix('r')?.parse().ok().filter(|n| *n < 16);
    named.or_else(numbered)
}

/// The rows of the table that have this mnemonic, the narrower ones first.
fn rows(word: &str) -> impl Iterator<Item = usize> + '_ {
    (0..PATTERNS.len()).filter(move |row| match syntax_of(*row).0 {
        "Bcond" => word.strip_prefix('b').is_some_and(|condition| {
            CONDITIONS.contains(&condition) || SAME.iter().any(|(name, _)| *name == condition)
        }),
        "CPSIE/CPSID" => matches!(word, "cpsie" | "cpsid"),
        mnemonic => mnemonic.eq_ignore_ascii_case(word),
    })
}

/// The mnemonic of a row, and the form of its operands.
fn syntax_of(row: usize) -> (&'static str, &'static str) {
    let syntax = PATTERNS[row].syntax;
    syntax.split_once(' ').unwrap_or((syntax, ""))
}

/// In bytes.
fn length_of(row: usize) -> usize {
    if PATTERNS[row].wide {
        4
    } else {
        2
    }
}

/// The parts of the diagram, from the highest bit down: the name of a field with its width, or bits without a name.
fn diagram(row: usize) -> impl Iterator<Item = (&'static str, u32, u32)> {
    let parts = PATTERNS[row].diagram.split_whitespace();
    parts.filter(|part| *part != "/").map(|part| {
        if let Some((name, bits)) = part.split_once(':') {
            return (name, bits.parse().unwrap_or(0), 0);
        }
        let bits = part.bytes().filter(|c| matches!(c, b'0' | b'1'));
        let (length, value) = bits.fold((0, 0), |(n, value), c| {
            (n + 1, value << 1 | u32::from(c == b'1'))
        });
        ("", length, value)
    })
}

/// How many bits the field `name` has, or 0.
fn width(row: usize, name: &str) -> u32 {
    diagram(row)
        .find(|(field, ..)| *field == name)
        .map_or(0, |(_, bits, _)| bits)
}

/// The field with the highest bit of a register that has only three where the others stand, and the name of that one.
fn high_bit(row: usize) -> Option<(&'static str, &'static str)> {
    let pairs = [("DN", "Rdn"), ("DM", "Rdm"), ("N", "Rn"), ("D", "Rd")];
    pairs.into_iter().find(|(high, _)| width(row, high) == 1)
}

/// The operands, between the commas that are not within a list. `[r0]` is `[r0,#0]`.
fn pieces(operands: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let (mut start, mut depth) = (0, 0);
    for (at, c) in operands.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                found.push(&operands[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    found.extend((!operands.is_empty()).then(|| &operands[start..]));
    if let Some(alone) = found.last().copied().filter(|_| !operands.contains('{')) {
        if let Some(base) = alone.strip_suffix(']').filter(|t| t.starts_with('[')) {
            let last = found.len() - 1;
            found[last] = base;
            found.push("#0]");
        }
    }
    found
}

/// Without the spaces, and with the names of registers in small letters.
fn compact(text: &str) -> String {
    let mut made = String::new();
    let mut quoted = false;
    for c in text.chars() {
        quoted ^= c == '\'';
        if quoted || !c.is_whitespace() {
            made.push(c);
        }
    }
    let is_register = |word: &str| register(&word.to_lowercase()).is_some();
    let words = made.split_inclusive(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    words
        .map(|word| {
            let name = word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
            if is_register(name) {
                word.to_lowercase()
            } else {
                word.into()
            }
        })
        .collect()
}

fn is_name(text: &str) -> bool {
    let is_part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.chars().all(is_part)
        && text.starts_with(|c: char| !c.is_ascii_digit())
        && register(text).is_none()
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
fn statements(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let (mut start, mut end, mut quote) = (0, line.len(), None);
    let mut before = ' ';
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(mark), _) if c == mark && before != '\\' => quote = None,
            (None, ';') => {
                found.push(&line[start..at]);
                start = at + 1;
            }
            (None, '@') => {
                end = at;
                break;
            }
            (None, '/') if before == '/' => {
                end = at - 1;
                break;
            }
            _ => {}
        }
        before = if before == '\\' { ' ' } else { c };
    }
    found.push(&line[start..end]);
    found
}

#[cfg(test)]
mod tests;
