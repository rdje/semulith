//! Programs as text: an assembler and its inverse, both from the instruction table.
//!
//! The definition gives each encoding with its syntax and its diagram ([`crate::definition::PATTERNS`]), and the manual's other names for some of
//! them ([`crate::definition::ALIASES`]). [`assemble`] looks for the row whose syntax a line has, and puts what stands at the places of the letters
//! into the diagram's bits. [`text_of`] goes the other way. So neither knows an instruction that the processor does not have.
//!
//! The text is that of the usual assemblers, so that one of them can check this one. The crate `semulith-asm` says what a text can have, and does
//! everything that is the same for all processors. What this one adds:
//!
//! - a comment begins with `;`, and `$` stands between two statements of a line;
//! - `.word` and `.hword` have two bytes, and `.long` has four;
//! - every address in a text counts bytes, also that of a label among the instructions, and what JMP, CALL and a branch name. `pm(x)` is the same
//!   place counted in words, as ICALL, IJMP and a table of addresses want it;
//! - `lo8(x)`, `hi8(x)` and `hh8(x)` are the first, second and third byte of a value, and `pm_lo8(x)` and `pm_hi8(x)` are those of `pm(x)`.

use crate::decode;
use crate::definition::{Alias, Pattern, ALIASES, PATTERNS};
use semulith_asm::{pieces, Language, Line, Outcome};
use std::collections::BTreeMap;

pub use semulith_asm::{Program, Refused};

/// The halves of the three pairs that have a name (section 2.3), and the pairs.
const NAMED: [(&str, u32); 6] = [
    ("xl", 26),
    ("xh", 27),
    ("yl", 28),
    ("yh", 29),
    ("zl", 30),
    ("zh", 31),
];
const PAIRS: [&str; 3] = ["x", "y", "z"];
/// The bytes of a program that a counter of sixteen bits reaches. A branch over the end comes to the beginning.
const PROGRAM: u32 = 1 << 17;

/// The instructions of this processor for the shared assembler.
#[derive(Debug)]
struct Avr;

impl Language for Avr {
    const COMMENTS: &'static [&'static str] = &[";"];
    const SEPARATOR: char = '$';
    const VALUES: &'static [(&'static str, usize)] = &[("word", 2), ("hword", 2), ("long", 4)];

    fn is_register(&self, name: &str) -> bool {
        register(name).is_some() || PAIRS.contains(&name)
    }

    fn length(&self, word: &str, _operands: &str) -> Outcome<usize> {
        let alias = aliases(word).next();
        let row = alias.map_or(word, |alias| split(alias.is).0);
        let row = rows(row).next();
        row.map(length_of)
            .ok_or_else(|| format!("no instruction `{word}`"))
    }

    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>> {
        let direct = rows(line.word).map(|row| (row, Ok(line.operands.into())));
        let through = aliases(line.word).flat_map(|alias| {
            let operands = through_alias(alias, line.operands);
            rows(split(alias.is).0).map(move |row| (row, operands.clone()))
        });
        let mut why = String::new();
        for (row, operands) in direct.chain(through) {
            match operands.and_then(|operands: String| encoded(row, &operands, line)) {
                Ok(op) => {
                    let (first, second) = ((op >> 16) as u16, op as u16);
                    let words = if row.wide {
                        vec![first, second]
                    } else {
                        vec![second]
                    };
                    return Ok(words.into_iter().flat_map(u16::to_le_bytes).collect());
                }
                // The reason of a value is better than that of a form, which is empty.
                Err(reason) if !reason.is_empty() => why = reason,
                Err(_) => {}
            }
        }
        if why.is_empty() {
            why = format!("`{}` does not take `{}`", line.word, line.operands);
        }
        Err(why)
    }

    fn function(&self, name: &str, value: u32) -> Option<u32> {
        let byte = |n: u32, value: u32| value >> (8 * n) & 0xFF;
        Some(match name {
            "lo8" => byte(0, value),
            "hi8" => byte(1, value),
            "hh8" => byte(2, value),
            "pm" => value / 2,
            "pm_lo8" => byte(0, value / 2),
            "pm_hi8" => byte(1, value / 2),
            _ => return None,
        })
    }
}

/// Assemble `text` for the address `base` in bytes, a multiple of 4.
///
/// # Errors
/// The first line that is not understood, or that asks for what an instruction cannot do.
pub fn assemble(base: u32, text: &str) -> Result<Program, Refused> {
    semulith_asm::assemble(Avr, base, text)
}

/// The operands that the row behind a name gets.
fn through_alias(alias: &Alias, operands: &str) -> Outcome<String> {
    let (these, wanted) = (pieces(operands, ','), pieces(split(alias.syntax).1, ','));
    if these.len() != wanted.len() {
        return Err(String::new());
    }
    let mut names = BTreeMap::new();
    for (this, wanted) in these.iter().zip(wanted) {
        let this_text = match wanted {
            "Rd" | "Rr" => (*this).into(),
            "Y" | "Z" if this.eq_ignore_ascii_case(wanted) => continue,
            "K" | "k" if !is_register(this) => format!("({this})"),
            _ => return Err(String::new()),
        };
        names.insert(wanted, this_text);
    }
    // `0xFF-K`: the names stand between signs, commas and numbers.
    let words = split(alias.is).1;
    let words = words.split_inclusive(|c: char| !c.is_ascii_alphanumeric());
    Ok(words
        .map(|word| {
            let name = word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
            let text = names.get(name).map_or(name, String::as_str);
            text.to_string() + &word[name.len()..]
        })
        .collect())
}

/// The instruction of a row with these operands. The reason is empty if they have another form.
fn encoded(row: &Pattern, operands: &str, line: &Line<'_>) -> Outcome<u32> {
    let other = || Err(String::new());
    let (these, wanted) = (pieces(operands, ','), pieces(split(row.syntax).1, ','));
    if these.len() != wanted.len() {
        return other();
    }
    let mut fields = BTreeMap::new();
    for (this, wanted) in these.iter().zip(wanted) {
        let (letter, value) = match wanted {
            "Rd" | "Rr" => {
                let letter = wanted.as_bytes()[1];
                let field = register(this).and_then(|number| field_of(row, letter, number));
                match field {
                    Some(field) => (letter, field),
                    None => return other(),
                }
            }
            "Y+q" | "Z+q" => {
                let distance = this.get(2..).filter(|_| {
                    let pair = this.get(..2);
                    pair.is_some_and(|pair| pair.eq_ignore_ascii_case(&wanted[..2]))
                });
                let Some(distance) = distance else {
                    return other();
                };
                (b'q', number(row, b'q', line.value(distance)?)?)
            }
            _ if wanted.len() > 1 || wanted == "X" || wanted == "Z" => {
                if !this.eq_ignore_ascii_case(wanted) {
                    return other();
                }
                continue;
            }
            _ if is_register(this) => return other(),
            "k" => (b'k', place(row, line.value(this)?, line.at)?),
            _ => {
                let letter = wanted.as_bytes()[0];
                (letter, number(row, letter, line.value(this)?)?)
            }
        };
        fields.insert(letter, value);
    }
    let mut op = 0;
    let mut left: BTreeMap<u8, u32> = fields.keys().map(|n| (*n, width(row, *n))).collect();
    for bit in bits(row) {
        op = op << 1
            | match left.get_mut(&bit) {
                Some(left) => {
                    *left -= 1;
                    fields[&bit] >> *left & 1
                }
                None => u32::from(bit == b'1'),
            };
    }
    Ok(op)
}

/// A number that a field holds as it is. One of eight bits can also be a negative one.
fn number(row: &Pattern, letter: u8, value: u32) -> Outcome<u32> {
    let bits = width(row, letter);
    let most = (1_u32 << bits) - 1;
    let least = if bits == 8 { -128 } else { 0 };
    let signed = value as i32;
    if value <= most || (least..0).contains(&signed) {
        return Ok(value & most);
    }
    Err(format!("{signed} is not between {least} and {most}"))
}

/// What the field `k` holds: an address of the data, or a place in the program, which stands in the text in bytes.
fn place(row: &Pattern, target: u32, at: u32) -> Outcome<u32> {
    let bits = width(row, b'k');
    if bits == 16 {
        return number(row, b'k', target);
    }
    if !target.is_multiple_of(2) {
        return Err(format!("no instruction can begin at {target:#x}"));
    }
    let is_long = row.wide;
    let distance = (target.wrapping_sub(at + 2) << 15) as i32 >> 16;
    let reach = 1 << (bits - 1);
    let (field, is_there) = if is_long {
        (target / 2, (target / 2) >> bits == 0)
    } else {
        let is_near = target < PROGRAM && (-reach..reach).contains(&distance);
        (distance as u32 & ((1 << bits) - 1), is_near)
    };
    if is_there {
        Ok(field)
    } else {
        Err(format!("{target:#x} is out of reach"))
    }
}

/// The instruction `op` at the address `at`, in bytes, as text: 16 bits, or 32 if [`decode::is_wide`] says so of its first word, which is then
/// the upper half. `None` if there is no such instruction.
#[must_use]
pub fn text_of(op: u32, at: u32) -> Option<String> {
    let table = decode::table();
    let first = if op >> 16 == 0 { op } else { op >> 16 };
    let row = PATTERNS.get(usize::from(table[first as usize]))?;
    if row.wide != (op >> 16 != 0) {
        return None;
    }
    let mut fields = BTreeMap::new();
    let count = 8 * length_of(row);
    for (n, letter) in bits(row).enumerate() {
        let bit = op >> (count - 1 - n) & 1;
        let field = fields.entry(letter).or_insert(0);
        *field = *field << 1 | bit;
    }
    let usual = ALIASES.iter().find_map(|alias| {
        let (word, form) = split(alias.is);
        let number = pieces(form, ',').first()?.parse::<u32>().ok()?;
        let is_it = word == split(row.syntax).0 && fields.get(&b's') == Some(&number);
        is_it.then_some(alias.syntax)
    });
    let (word, form) = split(usual.unwrap_or(row.syntax));
    let said: Vec<_> = pieces(form, ',')
        .into_iter()
        .map(|wanted| match wanted {
            "Rd" | "Rr" => {
                let letter = wanted.as_bytes()[1];
                format!("r{}", register_in(row, letter, fields[&letter]))
            }
            "Y+q" | "Z+q" => format!("{}{}", &wanted[..2], fields[&b'q']),
            "k" => format!("{:#x}", target_of(row, fields[&b'k'], at)),
            "A" | "K" => format!("{:#x}", fields[&wanted.as_bytes()[0]]),
            "b" | "s" => fields[&wanted.as_bytes()[0]].to_string(),
            _ => wanted.into(),
        })
        .collect();
    let text = format!("{} {}", word.to_lowercase(), said.join(", "));
    Some(text.trim_end().into())
}

/// The address that the field `k` stands for.
fn target_of(row: &Pattern, k: u32, at: u32) -> u32 {
    let bits = width(row, b'k');
    if bits == 16 {
        return k;
    }
    if row.wide {
        return 2 * k;
    }
    let distance = ((k << (32 - bits)) as i32 >> (32 - bits)) as u32;
    at.wrapping_add(2).wrapping_add(distance << 1) % PROGRAM
}

/// The number of a register, by its name in small letters.
fn register(name: &str) -> Option<u32> {
    let named = NAMED.iter().find(|(n, _)| *n == name).map(|(_, n)| *n);
    named.or_else(|| semulith_asm::numbered(name, 'r', 32))
}

fn is_register(name: &str) -> bool {
    Avr.is_register(&name.to_lowercase())
}

/// What an instruction has for a register: five bits name all of them, four and three those from R16 on, and two the pairs from R24 on. MOVW
/// has four bits for a pair.
fn field_of(row: &Pattern, letter: u8, number: u32) -> Option<u32> {
    let all = 0..1 << width(row, letter);
    all.into_iter()
        .find(|field| register_in(row, letter, *field) == number)
}

fn register_in(row: &Pattern, letter: u8, field: u32) -> u32 {
    match width(row, letter) {
        5 => field,
        4 if row.name == "movw" => 2 * field,
        2 => 24 + 2 * field,
        _ => 16 + field,
    }
}

/// The rows of the table that have this mnemonic.
fn rows(word: &str) -> impl Iterator<Item = &'static Pattern> + '_ {
    PATTERNS
        .iter()
        .filter(move |row| split(row.syntax).0.eq_ignore_ascii_case(word))
}

fn aliases(word: &str) -> impl Iterator<Item = &'static Alias> + '_ {
    ALIASES
        .iter()
        .filter(move |alias| split(alias.syntax).0.eq_ignore_ascii_case(word))
}

/// A mnemonic, and the form of its operands.
fn split(syntax: &'static str) -> (&'static str, &'static str) {
    syntax.split_once(' ').unwrap_or((syntax, ""))
}

/// In bytes.
fn length_of(row: &Pattern) -> usize {
    if row.wide {
        4
    } else {
        2
    }
}

/// The bits of the diagram, from the highest one down.
fn bits(row: &Pattern) -> impl Iterator<Item = u8> {
    row.diagram.bytes().filter(u8::is_ascii_alphanumeric)
}

/// How many bits the field of this letter has.
fn width(row: &Pattern, letter: u8) -> u32 {
    bits(row).filter(|bit| *bit == letter).count() as u32
}

#[cfg(test)]
mod tests;
