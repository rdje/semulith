//! Programs as text: an assembler and its inverse, both from the instruction table.
//!
//! The definition gives each encoding with its syntax and its diagram ([`crate::definition::PATTERNS`]). [`assemble`] looks for the row whose
//! syntax a line has, and puts what stands at the places of the names into the diagram's fields. [`text_of`] goes the other way. So neither
//! knows an instruction that the processor does not have, and a new row is known to both.
//!
//! The text is that of the usual assemblers, in the unified syntax, so that one of them can check this one. The crate `semulith-asm` says what a
//! text can have, and does everything that is the same for all processors. What this one adds:
//!
//! - a comment begins with `@` or `//`, and `;` stands between two statements of a line;
//! - `.word` has four bytes and `.hword` two;
//! - `ldr r0, =value` puts the value into a pool. The pool comes at `.ltorg`, and at the end;
//! - the address of a function is `name+1`, as a branch wants it.

use crate::decode::{self, NONE, WIDE};
use crate::definition::PATTERNS;
use semulith_asm::{Language, Line, Outcome};
use std::collections::BTreeMap;

pub use semulith_asm::{Program, Refused};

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

/// The instructions of this processor for the shared assembler.
#[derive(Debug)]
struct Thumb;

impl Language for Thumb {
    const COMMENTS: &'static [&'static str] = &["@", "//"];
    const SEPARATOR: char = ';';
    const VALUES: &'static [(&'static str, usize)] = &[("word", 4), ("hword", 2)];
    const HAS_POOLS: bool = true;

    fn is_register(&self, name: &str) -> bool {
        register(name).is_some()
    }

    fn length(&self, word: &str, _operands: &str) -> Outcome<usize> {
        let row = rows(word).next();
        row.map(length_of)
            .ok_or_else(|| format!("no instruction `{word}`"))
    }

    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>> {
        let (word, operands) = (line.word, line.operands);
        let mut why = String::new();
        for row in rows(word) {
            let mut fields = Fields::new(line);
            match fields.take(row, word, operands) {
                Ok(()) => {
                    let op = fields.place(row).to_le_bytes();
                    let high = &op[2..][..length_of(row) - 2];
                    return Ok([high, &op[..2]].concat());
                }
                // A form that does not fit gives no reason of its own. A value that does not fit gives one.
                Err(reason) if why.is_empty() => why = reason,
                Err(_) => {}
            }
        }
        if why.is_empty() {
            why = format!("`{word}` does not take `{operands}`");
        }
        Err(why)
    }
}

/// Assemble `text` for the address `base`, a multiple of 4.
///
/// # Errors
/// The first line that is not understood, or that asks for what an instruction cannot do.
pub fn assemble(base: u32, text: &str) -> Result<Program, Refused> {
    semulith_asm::assemble(Thumb, base, text)
}

/// What the operands of an instruction say, for each field of its diagram.
struct Fields<'a> {
    line: &'a Line<'a>,
    values: BTreeMap<&'static str, u32>,
}

impl<'a> Fields<'a> {
    fn new(line: &'a Line<'a>) -> Self {
        Self {
            line,
            values: BTreeMap::new(),
        }
    }

    /// Whether `operands` have the form of the row. The reason is empty if they have another one.
    fn take(&mut self, row: usize, word: &str, operands: &str) -> Outcome<()> {
        let (mnemonic, form) = syntax_of(row);
        if mnemonic == "Bcond" {
            let name = &word[1..];
            let name = SAME.iter().find(|(n, _)| *n == name).map_or(name, |s| s.1);
            let before = CONDITIONS.iter().take_while(|c| **c != name);
            self.values.insert("cond", before.count() as u32);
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
            return match self.line.value(this)? {
                0 => Ok(()),
                _ => Err("only 0 can stand here".into()),
            };
        }
        let value = self.line.value(this)?;
        let (field, step) = multiple(wanted);
        // The number of UDF.W is in two fields.
        if field == "imm5" && BY_32.contains(&syntax_of(row).0) {
            if !(1..=32).contains(&value) {
                return Err(format!("{} is not between 1 and 32", value as i32));
            }
            // In five bits 32 is 0.
            self.values.insert("imm5", value);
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
        let target = match self.line.place {
            Some(place) if this.starts_with('=') => place,
            _ => self.line.value(this)?,
        };
        let pc = self.line.at.wrapping_add(4);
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
                (name, _) => self.values[name],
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
    let is_long = op >> 16 != 0;
    let first = if is_long { op >> 16 } else { op };
    let row = match decode::table()[first as usize] {
        NONE => return None,
        WIDE => decode::wide(op),
        row => row,
    };
    let row = (row != NONE).then_some(usize::from(row))?;
    if (length_of(row) == 4) != is_long {
        return None;
    }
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
                let (field, step) = multiple(&inner[1..]);
                format!("#{}", fields[field] * step)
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

/// The field of an operand such as `imm5*4`, and what its value is multiplied by.
fn multiple(wanted: &str) -> (&str, u32) {
    match wanted.split_once('*') {
        Some((field, "2")) => (field, 2),
        Some((field, _)) => (field, 4),
        None => (wanted, 1),
    }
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
    named.or_else(|| semulith_asm::numbered(name, 'r', 16))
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
            return (name, bits.parse().unwrap_or_default(), 0);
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
    let mut found = semulith_asm::pieces(operands, ',');
    if let Some(alone) = found.last().copied().filter(|_| !operands.contains('{')) {
        if let Some(base) = alone.strip_suffix(']').filter(|t| t.starts_with('[')) {
            let last = found.len() - 1;
            found[last] = base;
            found.push("#0]");
        }
    }
    found
}

#[cfg(test)]
mod tests;
