//! How many cycles the Hazard3 takes for its instructions (RP2350 data sheet, §3.8.7).
//!
//! [`Pace`] is told of each instruction after it was executed and says how many cycles it took on a bus that never lets it wait. What the bus
//! adds is the board's. An instruction that has to wait for the one before, because it uses what that one loads, gets the cycle itself.
//!
//! The table leaves some things open, and the model takes the lower number: a signed division takes 18 cycles, although it may take 19 "depending
//! on sign correction"; an instruction that the table does not have, such as `fence` and those of the processor's own, takes one. An interrupt
//! that is taken costs what an exception does. A loop of one short instruction and its branch, whose first address is a multiple of four, never has
//! its branch predicted (§3.8.7.10.1); on the chip that ends when a fetch has to wait.

use crate::definition_hazard3::{FIELDS, INSNS};
use crate::definition_rv64gc::InsnDef;
use std::collections::HashMap;

/// An instruction that has been executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Executed {
    /// Its word. Of a short one only the lower half counts.
    pub word: u32,
    /// Where it stood.
    pub from: u64,
    /// Where the processor goes on.
    pub to: u64,
}

/// What the times of an instruction depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Kind {
    /// The registers that it needs in the second stage, one bit for each. The data of a store come later.
    needs: u32,
    /// The registers that come from the bus with it.
    loads: u32,
    /// Its cycles, without those for a branch that was not foreseen.
    cycles: u64,
    flow: Flow,
    /// It is an `lr.w` or an `sc.w`, or an atomic operation, which has its own access after one of these.
    is_exclusive: bool,
    length: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flow {
    On,
    Jump,
    Branch,
}

/// The times of one processor.
#[derive(Clone, Debug, Default)]
pub struct Pace {
    /// What the instructions are, by their words.
    known: HashMap<u32, Kind>,
    /// The last branch backwards that was taken (§3.8.7.10): where it is, and where it led.
    branch: Option<(u64, u64)>,
    /// The registers that the instruction before has loaded, and that it was an `lr.w` or `sc.w`.
    loaded: u32,
    was_exclusive: bool,
    /// The instruction before did not lead to the next one in the memory.
    has_jumped: bool,
}

impl Pace {
    /// A processor after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How many cycles an exception or an interrupt took, until the handler begins.
    pub fn traps(&mut self) -> u64 {
        self.loaded = 0;
        self.was_exclusive = false;
        self.has_jumped = true;
        TRAP
    }

    /// How many cycles this instruction took.
    pub fn takes(&mut self, step: Executed) -> u64 {
        let Executed { word, from, to } = step;
        let word = if word & 3 == 3 { word } else { word & 0xFFFF };
        let kind = *self.known.entry(word).or_insert_with(|| kind(word));
        // Its two halves are in two words of the memory, and after a jump both have to be fetched ([1] of §3.8.7.9).
        let is_split = self.has_jumped && kind.length == 4 && from & 2 != 0;
        let waits = kind.needs & self.loaded != 0 || self.was_exclusive && kind.is_exclusive;
        let mut cycles = kind.cycles + u64::from(is_split) + u64::from(waits);
        if kind.flow == Flow::Branch {
            cycles += u64::from(self.is_surprised(from, to, from + kind.length));
        }
        self.loaded = kind.loads;
        self.was_exclusive = kind.is_exclusive && kind.cycles == 1;
        self.has_jumped = to != from + kind.length;
        cycles
    }

    /// A branch at `from` led to `to`: whether that was not foreseen.
    fn is_surprised(&mut self, from: u64, to: u64, next: u64) -> bool {
        let is_taken = to != next;
        let known = self.branch.filter(|(at, _)| *at == from);
        // the loop of one short instruction is overlooked
        let is_foreseen = known.is_some_and(|(at, to)| to + 2 != at || to & 3 != 0);
        if is_taken && to < from {
            self.branch = Some((from, to));
        } else if known.is_some() {
            self.branch = None;
        }
        is_taken != is_foreseen
    }
}

/// `ecall` and `ebreak`, with the way to the handler.
const TRAP: u64 = 3;

/// The registers `s0` to `s7`, which three bits name in `cm.mva01s` and `cm.mvsa01`.
const SAVED: [u32; 8] = [8, 9, 18, 19, 20, 21, 22, 23];
const SP: u32 = 1 << 2;

/// The value of a field, 0 if the instruction does not have it.
fn field(insn: &InsnDef, word: u32, name: &str) -> Option<u32> {
    let field = FIELDS.iter().find(|field| field.name == name)?;
    insn.operands
        .contains(&name)
        .then(|| word >> field.lo & ((1 << (field.hi - field.lo + 1)) - 1))
}

/// The register that one of these fields names, as a bit. Three bits name one of `s0` to `a5`, and register 0 is none.
fn register(insn: &InsnDef, word: u32, names: &[&str]) -> u32 {
    let one = |name: &&str| {
        let number = field(insn, word, name)?;
        Some(if name.ends_with("_p") {
            number + 8
        } else {
            number
        })
    };
    names
        .iter()
        .filter_map(one)
        .fold(0, |all, number| all | 1 << number)
        & !1
}

fn kind(word: u32) -> Kind {
    let Some(insn) = INSNS.iter().find(|insn| word & insn.mask == insn.value) else {
        return Kind {
            needs: 0,
            loads: 0,
            cycles: 1,
            flow: Flow::On,
            is_exclusive: false,
            length: 4,
        };
    };
    let name = insn.name.trim_start_matches("c.");
    let is_store = matches!(name, "sb" | "sh" | "sw" | "swsp" | "sc.w") || name.starts_with("amo");
    let mut needs = register(
        insn,
        word,
        &[
            "rs1",
            "rs1_p",
            "rs1_n0",
            "c_rs1_n0",
            "rd_rs1_p",
            "rd_rs1_n0",
        ],
    );
    if !is_store {
        needs |= register(insn, word, &["rs2", "rs2_p", "c_rs2_n0"]);
    }
    if matches!(name, "lwsp" | "swsp" | "addi16sp" | "addi4spn") || name.starts_with("cm.p") {
        needs |= SP;
    }
    let is_load = matches!(
        name,
        "lb" | "lbu" | "lh" | "lhu" | "lw" | "lwsp" | "lr.w" | "sc.w"
    );
    let loads = if is_load {
        register(insn, word, &["rd", "rd_p", "rd_n0"])
    } else {
        0
    };
    // ra and so many of the others: the highest value stands for one more than its place
    let list = field(insn, word, "c_rlist").map_or(0, |list| {
        u64::from(list.saturating_sub(3) + u32::from(list == 15))
    });
    let pair = |name| 1 << SAVED[field(insn, word, name).unwrap_or(0) as usize];
    let (cycles, flow) = match name {
        "jal" | "jalr" | "j" | "jr" | "mret" => (2, Flow::Jump),
        "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" | "beqz" | "bnez" => (1, Flow::Branch),
        "div" | "divu" | "rem" | "remu" => (18, Flow::On),
        "wfi" => (2, Flow::On),
        "cm.push" | "cm.pop" => (1 + list, Flow::On),
        "cm.popret" => (2 + list.max(2), Flow::Jump),
        "cm.popretz" => (3 + list.max(2), Flow::Jump),
        "cm.mva01s" => {
            needs |= pair("c_sreg1") | pair("c_sreg2");
            (2, Flow::On)
        }
        "cm.mvsa01" => {
            needs |= 3 << 10;
            (2, Flow::On)
        }
        _ if name.starts_with("amo") => (4, Flow::On),
        _ => (1, Flow::On),
    };
    let is_exclusive = matches!(name, "lr.w" | "sc.w") || name.starts_with("amo");
    Kind {
        needs,
        loads,
        cycles,
        flow,
        is_exclusive,
        length: insn.length.into(),
    }
}

#[cfg(test)]
mod tests;
