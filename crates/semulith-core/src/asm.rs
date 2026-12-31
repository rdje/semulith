//! RISC-V programs as text: an assembler for the processors of 32 bits, from their own tables.
//!
//! The definition of a processor says which bits each of its instructions has, and which fields its operands fill ([`InsnDef`], [`FieldDef`]).
//! [`assemble`] puts the operands of a line there. So it knows no instruction that the processor does not have, and there is no second table of
//! encodings. The crate `semulith-asm` says what a text can have, and does everything that is the same for all processors.
//!
//! The text is that of the usual assemblers:
//!
//! - a comment begins with `#` or `//`, and `;` stands between two statements of a line;
//! - `.word` has four bytes, `.half` and `.hword` have two;
//! - a register has its number, `x10`, or the name that a call gives it, `a0`;
//! - the place of a load, a store or a jump is `4(sp)`, and also the three operands one after another, `sp, 4`, as the project's test programs
//!   write them. An instruction of the extension A has `(a0)`;
//! - a branch and `jal` name the address to which they go: a label or a number;
//! - `hi(x)` and `lo(x)` are the two parts of a value for LUI and for the instruction after it;
//! - the short names of the manual, as `mv`, `ret`, `beqz` or `csrw`, and `li`, `la`, `call` and `tail`. A `li` with a number takes one
//!   instruction if one is enough; with a name it takes two. `la`, `call` and `tail` always take two, and reach everything.
//!
//! Every instruction has four bytes. The short forms of two bytes have no text here; `.half` writes one.
//!
//! ```
//! use semulith_core::{asm, state_hazard3::ArchitecturalState};
//!
//! let hart = ArchitecturalState::zeroed_at(0x2000_0000);
//! let text = "
//!         la    a0, two           # two instructions
//!         lw    a0, (a0)
//!         addi  a0, a0, 40
//!         ebreak
//! two:    .word 2";
//! let program = asm::assemble(&hart, 0x2000_0000, text)?;
//! assert_eq!(program.bytes.len(), 24);
//! # Ok::<(), asm::Refused>(())
//! ```

use crate::definition_rv64gc::{FieldDef, InsnDef};
use crate::hart::Hart;
use semulith_asm::{numbered, pieces, Language, Line, Outcome};
use std::fmt;

pub use semulith_asm::{Program, Refused};

/// The names that the registers have for a call, by number.
const NAMES: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
    "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4",
    "t5", "t6",
];

/// A short name, how many operands it has, the instruction behind it, and what that one gets: `$1` is the first operand.
const SHORT: [(&str, usize, &str, &str); 35] = [
    ("nop", 0, "addi", "x0,x0,0"),
    ("mv", 2, "addi", "$1,$2,0"),
    ("not", 2, "xori", "$1,$2,-1"),
    ("neg", 2, "sub", "$1,x0,$2"),
    ("zext.b", 2, "andi", "$1,$2,255"),
    ("seqz", 2, "sltiu", "$1,$2,1"),
    ("snez", 2, "sltu", "$1,x0,$2"),
    ("sltz", 2, "slt", "$1,$2,x0"),
    ("sgtz", 2, "slt", "$1,x0,$2"),
    ("beqz", 2, "beq", "$1,x0,$2"),
    ("bnez", 2, "bne", "$1,x0,$2"),
    ("blez", 2, "bge", "x0,$1,$2"),
    ("bgez", 2, "bge", "$1,x0,$2"),
    ("bltz", 2, "blt", "$1,x0,$2"),
    ("bgtz", 2, "blt", "x0,$1,$2"),
    ("bgt", 3, "blt", "$2,$1,$3"),
    ("ble", 3, "bge", "$2,$1,$3"),
    ("bgtu", 3, "bltu", "$2,$1,$3"),
    ("bleu", 3, "bgeu", "$2,$1,$3"),
    ("j", 1, "jal", "x0,$1"),
    ("jal", 1, "jal", "x1,$1"),
    ("jr", 1, "jalr", "x0,$1,0"),
    ("jalr", 1, "jalr", "x1,$1,0"),
    ("ret", 0, "jalr", "x0,x1,0"),
    ("csrr", 2, "csrrs", "$1,$2,x0"),
    ("csrw", 2, "csrrw", "x0,$1,$2"),
    ("csrs", 2, "csrrs", "x0,$1,$2"),
    ("csrc", 2, "csrrc", "x0,$1,$2"),
    ("csrwi", 2, "csrrwi", "x0,$1,$2"),
    ("csrsi", 2, "csrrsi", "x0,$1,$2"),
    ("csrci", 2, "csrrci", "x0,$1,$2"),
    ("fence", 0, "fence", "0,iorw,iorw,x0,x0"),
    ("fence", 2, "fence", "0,$1,$2,x0,x0"),
    ("fence.i", 0, "fence.i", "0,x0,x0"),
    ("sgt", 3, "slt", "$1,$3,$2"),
];

/// The two instructions behind a name that reaches a far address: what comes first, its register, and what follows with which register for
/// the result. `$1` is the first operand.
const FAR: [(&str, usize, &str, &str, &str); 3] = [
    ("la", 2, "$1", "addi", "$1"),
    ("call", 1, "x1", "jalr", "x1"),
    ("tail", 1, "x6", "jalr", "x0"),
];

/// The orders of an instruction of the extension A: what is behind its name, and its bits `aq` and `rl`.
const ORDERS: [(&str, u32); 3] = [(".aqrl", 3 << 25), (".aq", 2 << 25), (".rl", 1 << 25)];

/// The instructions of one processor for the shared assembler.
struct Text {
    insns: &'static [InsnDef],
    fields: &'static [FieldDef],
    /// The registers for control and status, by name.
    csrs: Vec<(&'static str, u16)>,
}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} instructions", self.insns.len())
    }
}

/// An operand of an instruction that is really there.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Operand {
    /// As it stands in the text.
    Is(String),
    /// The upper part of a value, and the lower one.
    High(String),
    Low(String),
    /// The same of the distance to an address, from the first instruction of the statement.
    FarHigh(String),
    FarLow(String),
}

/// An instruction with its operands.
type Real = (String, Vec<Operand>);

/// Assemble `text` for the address `base`, a multiple of 4, with the instructions of this processor.
///
/// # Errors
/// The first line that is not understood, or that asks for what an instruction cannot do.
pub fn assemble<H: Hart>(hart: &H, base: u32, text: &str) -> Result<Program, Refused> {
    let own = hart.csr_meta().iter().map(|csr| (csr.name, csr.address));
    let others = hart.csr_others().iter().map(|csr| (csr.name, csr.address));
    let language = Text {
        insns: H::insns(),
        fields: H::fields(),
        csrs: own.chain(others).collect(),
    };
    semulith_asm::assemble(language, base, text)
}

impl Language for Text {
    const COMMENTS: &'static [&'static str] = &["#", "//"];
    const SEPARATOR: char = ';';
    const VALUES: &'static [(&'static str, usize)] = &[("word", 4), ("half", 2), ("hword", 2)];

    fn is_register(&self, name: &str) -> bool {
        register(name).is_some()
    }

    fn length(&self, word: &str, operands: &str) -> Outcome<usize> {
        Ok(4 * real(word, operands).len())
    }

    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>> {
        let mut bytes = Vec::new();
        for (name, operands) in real(line.word, line.operands) {
            let at = line.at + bytes.len() as u32;
            let word = self.word(&name, operands, line, at)?;
            bytes.extend(
                word.ok_or_else(|| format!("`{}` does not take `{}`", line.word, line.operands))?
                    .to_le_bytes(),
            );
        }
        Ok(bytes)
    }

    fn function(&self, name: &str, value: u32) -> Option<u32> {
        match name {
            "hi" => Some(high(value)),
            "lo" => Some(low(value)),
            _ => None,
        }
    }
}

/// The part of a value that LUI and AUIPC take: the other part is a number with a sign, and this one makes up for it.
const fn high(value: u32) -> u32 {
    value.wrapping_add(0x800) >> 12
}

const fn low(value: u32) -> u32 {
    ((value << 20) as i32 >> 20) as u32
}

/// The number of a register, by its name in small letters.
fn register(name: &str) -> Option<u32> {
    let named = NAMES.iter().position(|n| *n == name).map(|n| n as u32);
    named
        .or_else(|| (name == "fp").then_some(8))
        .or_else(|| numbered(name, 'x', 32))
}

/// A number as it stands in a text, without names and signs between.
fn literal(text: &str) -> Option<u32> {
    let (is_negative, digits) = text
        .strip_prefix('-')
        .map_or((false, text), |digits| (true, digits));
    let number = digits.strip_prefix("0x").map_or_else(
        || digits.parse().ok(),
        |hex| u32::from_str_radix(hex, 16).ok(),
    )?;
    Some(if is_negative {
        number.wrapping_neg()
    } else {
        number
    })
}

/// The instructions behind a statement, one or two.
fn real(word: &str, operands: &str) -> Vec<Real> {
    let these = if operands.is_empty() {
        Vec::new()
    } else {
        pieces(operands, ',')
    };
    let one = |name: &str, operands: Vec<Operand>| vec![(name.to_string(), operands)];
    let is = |text: &str| Operand::Is(text.into());
    let from = |form: &str| match form.strip_prefix('$').and_then(|n| n.parse::<usize>().ok()) {
        Some(n) => is(these[n - 1]),
        None => is(form),
    };
    if let Some((_, _, name, form)) = SHORT
        .iter()
        .find(|row| (row.0, row.1) == (word, these.len()))
    {
        return one(name, form.split(',').map(from).collect());
    }
    if let Some((_, count, first, then, result)) =
        FAR.iter().find(|row| (row.0, row.1) == (word, these.len()))
    {
        let place = these[count - 1];
        return vec![
            (
                "auipc".into(),
                vec![from(first), Operand::FarHigh(place.into())],
            ),
            (
                then.to_string(),
                vec![from(result), from(first), Operand::FarLow(place.into())],
            ),
        ];
    }
    if let ("li", [to, value]) = (word, &these[..]) {
        let (upper, lower) = (
            Operand::High((*value).into()),
            Operand::Low((*value).into()),
        );
        return match literal(value) {
            Some(number) if low(number) == number => one("addi", vec![is(to), is("x0"), lower]),
            Some(number) if low(number) == 0 => one("lui", vec![is(to), upper]),
            _ => vec![
                ("lui".into(), vec![is(to), upper]),
                ("addi".into(), vec![is(to), is(to), lower]),
            ],
        };
    }
    one(word, these.into_iter().map(is).collect())
}

/// The fields of an instruction in the order in which a text has them. A value that stands in two fields has both.
fn slots(row: &InsnDef) -> Vec<&'static [&'static str]> {
    let order: &[&'static [&'static str]] = match row.operands {
        ["rd", "rs1", "aq", "rl"] => &[&["rd"], &["rs1"]],
        ["rd", "rs1", "rs2", "aq", "rl"] => &[&["rd"], &["rs2"], &["rs1"]],
        ["imm12hi", ..] => &[&["rs2"], &["imm12hi", "imm12lo"], &["rs1"]],
        ["bimm12hi", ..] => &[&["rs1"], &["rs2"], &["bimm12hi", "bimm12lo"]],
        ["rd", "rs1", "csr"] => &[&["rd"], &["csr"], &["rs1"]],
        natural => return natural.chunks(1).collect(),
    };
    order.to_vec()
}

impl Text {
    /// The row of the table for this name, and the bits of its order.
    fn row(&self, name: &str) -> Outcome<(&'static InsnDef, u32)> {
        let named = |name: &str| self.insns.iter().find(|row| row.name == name);
        let ordered = || {
            ORDERS.iter().find_map(|(end, bits)| {
                let row = named(name.strip_suffix(end)?)?;
                row.operands.contains(&"aq").then_some((row, *bits))
            })
        };
        let (row, order) = named(name)
            .map(|row| (row, 0))
            .or_else(ordered)
            .ok_or_else(|| format!("no instruction `{name}`"))?;
        if row.length == 4 {
            Ok((row, order))
        } else {
            Err(format!("`{name}` has two bytes, and no text here"))
        }
    }

    /// The word of an instruction at the address `at`. `None` if its operands have another form.
    fn word(
        &self,
        name: &str,
        mut operands: Vec<Operand>,
        line: &Line<'_>,
        at: u32,
    ) -> Outcome<Option<u32>> {
        let (row, order) = self.row(name)?;
        let slots = slots(row);
        let is_atomic = row.operands.contains(&"aq");
        // `4(sp)` is two operands
        if let Some(Operand::Is(last)) = operands.last() {
            let place = last
                .strip_suffix(')')
                .and_then(|text| text.rsplit_once('('));
            if let Some((distance, base)) = place.filter(|(_, base)| register(base).is_some()) {
                let distance = Operand::Is(if distance.is_empty() { "0" } else { distance }.into());
                let base = Operand::Is(base.into());
                let last = match row.operands {
                    ["imm12hi", ..] => vec![distance, base],
                    ["rd", "rs1", "imm12"] => vec![base, distance],
                    _ if is_atomic && distance == Operand::Is("0".into()) => vec![base],
                    _ => return Ok(None),
                };
                operands.pop();
                operands.extend(last);
            } else if is_atomic {
                return Ok(None);
            }
        }
        if operands.len() != slots.len() {
            return Ok(None);
        }
        let mut word = row.value | order;
        for (operand, slot) in operands.iter().zip(slots) {
            let value = match (slot[0], operand) {
                ("rd" | "rs1" | "rs2", Operand::Is(text)) => match register(text) {
                    Some(number) => number,
                    None => return Ok(None),
                },
                ("csr", Operand::Is(text)) => match self
                    .csrs
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case(text))
                {
                    Some((_, address)) => (*address).into(),
                    None => between(line.value(text)?, 0, 0xFFF)?,
                },
                ("pred" | "succ", Operand::Is(text)) => match set_of(text) {
                    Some(set) => set,
                    None => between(line.value(text)?, 0, 15)?,
                },
                (field, operand) => self.number(field, operand, line, at)?,
            };
            for field in slot {
                word |= self.placed(field, value);
            }
        }
        Ok(Some(word))
    }

    /// The value of an operand that is no register, if its field can hold it.
    fn number(&self, field: &str, operand: &Operand, line: &Line<'_>, at: u32) -> Outcome<u32> {
        let far = |text: &str| line.value(text).map(|value| value.wrapping_sub(line.at));
        let value = match operand {
            Operand::Is(text) => line.value(text)?,
            Operand::High(text) => high(line.value(text)?),
            Operand::Low(text) => low(line.value(text)?),
            Operand::FarHigh(text) => high(far(text)?),
            Operand::FarLow(text) => low(far(text)?),
        };
        let reach = match field {
            "imm12" | "imm12hi" => return between(value, -0x800, 0x7FF),
            "bimm12hi" => 0x1000,
            "jimm20" => 0x10_0000,
            _ => {
                let field = self.field(field);
                return between(value, 0, (1 << (field.hi - field.lo + 1)) - 1);
            }
        };
        let distance = value.wrapping_sub(at);
        if !distance.is_multiple_of(2) {
            return Err(format!("no instruction can begin at {value:#x}"));
        }
        if (-reach..reach).contains(&(distance as i32)) {
            Ok(distance)
        } else {
            Err(format!("{value:#x} is out of reach"))
        }
    }

    fn field(&self, name: &str) -> &'static FieldDef {
        let field = self.fields.iter().find(|field| field.name == name);
        field.expect("every operand of the table names a field")
    }

    /// The bits of a value that this field holds, at their place in the word.
    fn placed(&self, name: &str, value: u32) -> u32 {
        let field = self.field(name);
        let whole = [(field.hi - field.lo, 0)];
        let pieces = match name {
            "imm12hi" => &[(11, 5)],
            _ if field.scatter.is_empty() => &whole,
            _ => field.scatter,
        };
        let bits = pieces.iter().fold(0, |bits, (high, low)| {
            let count = high - low + 1;
            bits << count | value >> low & ((1 << count) - 1)
        });
        bits << field.lo
    }
}

/// The value, if it is not below `least` and not above `most`.
fn between(value: u32, least: i32, most: i32) -> Outcome<u32> {
    if (least..=most).contains(&(value as i32)) {
        Ok(value)
    } else {
        Err(format!(
            "{} is not between {least} and {most}",
            value as i32
        ))
    }
}

/// What a fence keeps in order: some of the letters `i`, `o`, `r` and `w`, in this order.
fn set_of(text: &str) -> Option<u32> {
    let mut left = "iorw";
    let mut bits = 0;
    for letter in text.chars() {
        let at = left.find(letter)?;
        bits |= 1 << (left.len() - 1 - at);
        left = &left[at + 1..];
    }
    (bits != 0).then_some(bits)
}

#[cfg(test)]
mod tests;
