//! Finding a word's row in the instruction table, and its operands, without a search.
//!
//! The table is data, and two plain rules read it: the first row whose fixed bits match, and
//! [`extract`]. Every step used to run both. The generated table is now asked once instead: each row
//! goes into a bucket for every value of the opcode and `funct3` bits it can have, in table order,
//! and [`extract`]'s own answers say which word bit each operand bit is. A row outside a word's
//! bucket cannot match that word, so the first match in the bucket is the first in the table.
//!
//! A program runs the same words again and again, so what the index says of a word is remembered, and
//! so are the operands of a compressed word's expansion. Both depend on the word alone.
//!
//! Any other table, such as a test's with one wrong row, still goes through the two plain rules.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

use super::{extract, touches_fp_state};
use crate::definition_rv64gc::{Expansion, InsnDef, Sem, INSNS};

/// The word bits that pick a bucket: the opcode, and `funct3` where 32-bit words have it.
const KEY: u32 = 0x707F;
const BUCKETS: usize = 1 << 10;

/// No row has more operands, and no expansion binds more.
const MOST: usize = 5;

/// An instruction's operands by name, each with its value and its width in bits.
#[derive(Clone, Copy)]
pub(super) struct Operands {
    held: [(&'static str, u64, u32); MOST],
    count: usize,
}

impl Operands {
    pub(super) const fn new() -> Self {
        Self {
            held: [("", 0, 0); MOST],
            count: 0,
        }
    }

    /// # Panics
    /// With more than [`MOST`] operands.
    pub(super) fn push(&mut self, name: &'static str, value: u64, width: u32) {
        self.held[self.count] = (name, value, width);
        self.count += 1;
    }

    /// The table's trees and its rows mostly share the text of a name, so its place is compared first.
    pub(super) fn get(&self, name: &str) -> Option<(u64, u32)> {
        let held = &self.held[..self.count];
        held.iter()
            .find(|(held, ..)| std::ptr::eq(*held, name))
            .or_else(|| held.iter().find(|(held, ..)| *held == name))
            .map(|&(_, value, width)| (value, width))
    }
}

/// Word bits that move together into an operand.
struct Wires {
    mask: u32,
    /// How far up they move; down, where negative.
    up: i32,
}

struct Operand {
    name: &'static str,
    width: u32,
    wires: Vec<Wires>,
}

/// One row, with what a step asks of it.
struct Row {
    insn: &'static InsnDef,
    touches_fp: bool,
    operands: Vec<Operand>,
}

/// Whether `sem` is a function of the instruction word: nothing in it reads the hart or the memory.
fn of_the_word(sem: &Sem) -> bool {
    match sem {
        Sem::Lit(_) | Sem::Imm(_) | Sem::Field(_) => true,
        Sem::Trunc(_, a) | Sem::Sext(_, a) | Sem::Zext(_, a) | Sem::Bits(_, _, a) => of_the_word(a),
        Sem::Add(a, b)
        | Sem::And(a, b)
        | Sem::Or(a, b)
        | Sem::Shl(a, b)
        | Sem::Shr(a, b)
        | Sem::Eq(a, b)
        | Sem::Ne(a, b) => of_the_word(a) && of_the_word(b),
        _ => false,
    }
}

struct Index {
    rows: Vec<Row>,
    /// Each bucket's rows, in table order.
    buckets: Vec<Vec<u16>>,
    parcels: bool,
}

fn bucket(word: u32) -> usize {
    (word & 0x7F | (word & 0x7000) >> 5) as usize
}

/// A word in the bucket, its other bits zero.
fn key(bucket: usize) -> u32 {
    let bucket = bucket as u32;
    bucket & 0x7F | (bucket & 0x380) << 5
}

/// Which word bit each operand bit is, read from [`extract`]'s answers to the 32 one-bit words.
fn wire(insn: &'static InsnDef) -> Vec<Operand> {
    let mut operands: Vec<Operand> = extract(insn, 0)
        .into_iter()
        .map(|(name, _, width)| Operand {
            name,
            width,
            wires: Vec::new(),
        })
        .collect();
    for from in 0..u32::BITS {
        for (operand, (_, value, _)) in operands.iter_mut().zip(extract(insn, 1 << from)) {
            for to in (0..u64::BITS).filter(|to| value >> to & 1 == 1) {
                let up = to as i32 - from as i32;
                match operand.wires.iter_mut().find(|wires| wires.up == up) {
                    Some(wires) => wires.mask |= 1 << from,
                    None => operand.wires.push(Wires {
                        mask: 1 << from,
                        up,
                    }),
                }
            }
        }
    }
    operands
}

fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| Index {
        rows: INSNS
            .iter()
            .map(|insn| Row {
                insn,
                touches_fp: touches_fp_state(insn.effect),
                operands: wire(insn),
            })
            .collect(),
        buckets: (0..BUCKETS)
            .map(|bucket| {
                (0..)
                    .zip(INSNS)
                    .filter(|(_, insn)| (key(bucket) ^ insn.value) & insn.mask & KEY == 0)
                    .map(|(row, _)| row)
                    .collect()
            })
            .collect(),
        parcels: INSNS.iter().any(|insn| insn.length == 2),
    })
}

/// What a step needs to know of the word it fetched. It is shared, not copied.
pub(super) struct Decoded<'a> {
    pub(super) insn: &'a InsnDef,
    pub(super) touches_fp: bool,
    pub(super) operands: Operands,
    /// What still has to turn a compressed word's fields into its base instruction's operands.
    pub(super) expansion: Option<&'static Expansion>,
}

/// How many words are remembered, each in the one place that its bits give it.
const REMEMBERED: usize = 1 << 12;

type Remembered = Option<(u32, Rc<Decoded<'static>>)>;

thread_local! {
    static MEMORY: RefCell<Vec<Remembered>> = const { RefCell::new(Vec::new()) };
}

fn place(word: u32) -> usize {
    (word.wrapping_mul(0x9E37_79B1) >> 20) as usize
}

fn remembered(word: u32) -> Option<Rc<Decoded<'static>>> {
    MEMORY.with_borrow(|memory| match memory.get(place(word)) {
        Some(Some((held, decoded))) if *held == word => Some(Rc::clone(decoded)),
        _ => None,
    })
}

fn remember(word: u32, decoded: &Rc<Decoded<'static>>) {
    MEMORY.with_borrow_mut(|memory| {
        if memory.is_empty() {
            memory.resize(REMEMBERED, None);
        }
        memory[place(word)] = Some((word, Rc::clone(decoded)));
    });
}

/// An instruction table, with the index where there is one.
pub(super) struct Table<'a> {
    insns: &'a [InsnDef],
    index: Option<&'static Index>,
}

impl<'a> Table<'a> {
    pub(super) fn new(insns: &'a [InsnDef]) -> Self {
        Self {
            insns,
            index: std::ptr::eq(insns, INSNS).then(index),
        }
    }

    /// Whether the table has 16-bit rows, so that a fetch is made of parcels.
    pub(super) fn parcels(&self) -> bool {
        self.index.map_or_else(
            || self.insns.iter().any(|insn| insn.length == 2),
            |index| index.parcels,
        )
    }

    pub(super) fn decode(&self, word: u32) -> Option<Rc<Decoded<'a>>> {
        let Some(index) = self.index else {
            return plain(self.insns, word).map(Rc::new);
        };
        index.decode(word)
    }

    /// `word`, whose expansion gave `operands`. The next step with that word finds them ready, if they
    /// follow from the word alone.
    pub(super) fn expanded(
        &self,
        word: u32,
        decoded: &Decoded<'a>,
        operands: Operands,
    ) -> Rc<Decoded<'a>> {
        let follows = decoded.expansion.is_some_and(follows_from_the_word);
        if let Some(row) = self
            .index
            .filter(|_| follows)
            .and_then(|index| index.row(word))
        {
            let ready = Rc::new(Decoded {
                insn: row.insn,
                touches_fp: row.touches_fp,
                operands,
                expansion: None,
            });
            remember(word, &ready);
            return ready;
        }
        Rc::new(Decoded {
            insn: decoded.insn,
            touches_fp: decoded.touches_fp,
            operands,
            expansion: None,
        })
    }
}

impl Index {
    fn row(&self, word: u32) -> Option<&Row> {
        self.buckets[bucket(word)]
            .iter()
            .map(|row| &self.rows[usize::from(*row)])
            .find(|row| word & row.insn.mask == row.insn.value)
    }

    fn decode(&self, word: u32) -> Option<Rc<Decoded<'static>>> {
        if let Some(decoded) = remembered(word) {
            return Some(decoded);
        }
        let row = self.row(word)?;
        let mut operands = Operands::new();
        for operand in &row.operands {
            let value = operand.wires.iter().fold(0, |value, wires| {
                let bits = u64::from(word & wires.mask);
                value
                    | if wires.up < 0 {
                        bits >> -wires.up
                    } else {
                        bits << wires.up
                    }
            });
            operands.push(operand.name, value, operand.width);
        }
        let decoded = Rc::new(Decoded {
            insn: row.insn,
            touches_fp: row.touches_fp,
            operands,
            expansion: row.insn.expansion,
        });
        if decoded.expansion.is_none() {
            remember(word, &decoded);
        }
        Some(decoded)
    }
}

fn follows_from_the_word(expansion: &Expansion) -> bool {
    expansion.reserved.is_none_or(of_the_word)
        && expansion
            .bindings
            .iter()
            .all(|binding| of_the_word(binding.value))
}

/// The two plain rules.
fn plain(insns: &[InsnDef], word: u32) -> Option<Decoded<'_>> {
    let insn = insns.iter().find(|insn| word & insn.mask == insn.value)?;
    let mut operands = Operands::new();
    for (name, value, width) in extract(insn, word) {
        operands.push(name, value, width);
    }
    Some(Decoded {
        insn,
        touches_fp: touches_fp_state(insn.effect),
        operands,
        expansion: insn.expansion,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(word: u32) {
        let (indexed, plain) = (Table::new(INSNS).decode(word), plain(INSNS, word));
        match (indexed, plain) {
            (None, None) => {}
            (Some(indexed), Some(plain)) => {
                assert!(std::ptr::eq(indexed.insn, plain.insn), "{word:#010x}");
                assert_eq!(indexed.touches_fp, plain.touches_fp, "{word:#010x}");
                assert_eq!(indexed.operands.count, plain.operands.count);
                assert_eq!(indexed.operands.held, plain.operands.held, "{word:#010x}");
            }
            (indexed, _) => panic!("{word:#010x}: the index finds {}", indexed.is_some()),
        }
    }

    #[test]
    fn the_index_is_used_for_the_generated_table_alone() {
        assert!(Table::new(INSNS).index.is_some());
        assert!(Table::new(&INSNS[1..]).index.is_none());
        assert!(Table::new(INSNS).parcels() && !Table::new(&[]).parcels());
    }

    #[test]
    fn only_the_operands_held_are_found() {
        let mut operands = Operands::new();
        operands.push("rd", 7, 5);
        assert_eq!(operands.get("rd"), Some((7, 5)));
        assert_eq!(operands.get(""), None);
        // A name is found by its letters too, wherever they stand.
        assert_eq!(operands.get(&String::from("rd")), Some((7, 5)));
    }

    #[test]
    fn a_compressed_word_is_ready_once_it_was_expanded() {
        const ADDI: u32 = 0x0505; // c.addi a0, 1
        let table = Table::new(INSNS);
        for _ in 0..2 {
            let decoded = table.decode(ADDI).unwrap();
            assert!(decoded.expansion.is_some());
        }
        let mut operands = Operands::new();
        operands.push("rd", 10, 5);
        let decoded = table.decode(ADDI).unwrap();
        for ready in [
            table.expanded(ADDI, &decoded, operands),
            table.decode(ADDI).unwrap(),
        ] {
            assert!(ready.expansion.is_none() && std::ptr::eq(ready.insn, decoded.insn));
            assert_eq!(ready.operands.get("rd"), Some((10, 5)));
        }
    }

    #[test]
    fn what_reads_the_hart_does_not_follow_from_the_word() {
        for insn in INSNS {
            assert!(
                insn.expansion.is_none_or(follows_from_the_word),
                "{}",
                insn.name
            );
        }
        const REG: &Sem = &Sem::Reg("rs1");
        const LIT: &Sem = &Sem::Lit(1);
        for sem in [
            REG,
            &Sem::Pc,
            &Sem::Add(LIT, REG),
            &Sem::Add(REG, LIT),
            &Sem::Trunc(3, REG),
        ] {
            assert!(!of_the_word(sem), "{sem:?}");
        }
        assert!(of_the_word(&Sem::Add(LIT, LIT)));
    }

    #[test]
    fn every_16_bit_word_reads_as_by_the_plain_rules() {
        for word in 0..=0xFFFF {
            same(word);
        }
    }

    /// Every row's own words, with its free bits drawn at random, and words drawn whole.
    #[test]
    fn words_of_every_row_and_random_words_read_as_by_the_plain_rules() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut draw = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u32
        };
        for insn in INSNS {
            for free in [0, u32::MAX] {
                same(insn.value | free & !insn.mask);
            }
            for _ in 0..200 {
                same(insn.value | draw() & !insn.mask);
            }
        }
        for _ in 0..200_000 {
            same(draw());
        }
    }
}
