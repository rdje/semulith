//! The contract checks of the pins, realized (`MCU-FE310.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the blocks that each break one of the
//! contract's 25 obligations.
//!
//! Seven obligations record what the manual leaves open. Their examinations hold the model to its own choice,
//! which is not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-GPIO-MAP-POS",
        obligation: "OB-GPIO-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-GPIO-MAP-NEG",
        obligation: "OB-GPIO-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersReversed),
    },
    ContractCheck {
        id: "CHK-GPIO-ACCESS-OTHER-POS",
        obligation: "OB-GPIO-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-GPIO-ACCESS-OTHER-NEG",
        obligation: "OB-GPIO-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-GPIO-RESERVED-POS",
        obligation: "OB-GPIO-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-GPIO-RESERVED-NEG",
        obligation: "OB-GPIO-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-GPIO-INPUT-VAL-POS",
        obligation: "OB-GPIO-INPUT-VAL",
        evidence: Evidence::Keeps(input_val),
    },
    ContractCheck {
        id: "CHK-GPIO-INPUT-VAL-NEG",
        obligation: "OB-GPIO-INPUT-VAL",
        evidence: Evidence::Refuses(input_val, Wrong::ReadsUngated),
    },
    ContractCheck {
        id: "CHK-GPIO-INPUT-VAL-WRITE-POS",
        obligation: "OB-GPIO-INPUT-VAL-WRITE",
        evidence: Evidence::Keeps(input_val_write),
    },
    ContractCheck {
        id: "CHK-GPIO-INPUT-VAL-WRITE-NEG",
        obligation: "OB-GPIO-INPUT-VAL-WRITE",
        evidence: Evidence::Refuses(input_val_write, Wrong::InputValKeeps),
    },
    ContractCheck {
        id: "CHK-GPIO-OUTPUT-POS",
        obligation: "OB-GPIO-OUTPUT",
        evidence: Evidence::Keeps(drives_outputs),
    },
    ContractCheck {
        id: "CHK-GPIO-OUTPUT-NEG",
        obligation: "OB-GPIO-OUTPUT",
        evidence: Evidence::Refuses(drives_outputs, Wrong::DrivesAlways),
    },
    ContractCheck {
        id: "CHK-GPIO-OUTPUT-VAL-READ-POS",
        obligation: "OB-GPIO-OUTPUT-VAL-READ",
        evidence: Evidence::Keeps(output_val_read),
    },
    ContractCheck {
        id: "CHK-GPIO-OUTPUT-VAL-READ-NEG",
        obligation: "OB-GPIO-OUTPUT-VAL-READ",
        evidence: Evidence::Refuses(output_val_read, Wrong::OutputValReadsThePin),
    },
    ContractCheck {
        id: "CHK-GPIO-PULL-UP-POS",
        obligation: "OB-GPIO-PULL-UP",
        evidence: Evidence::Keeps(pull_up),
    },
    ContractCheck {
        id: "CHK-GPIO-PULL-UP-NEG",
        obligation: "OB-GPIO-PULL-UP",
        evidence: Evidence::Refuses(pull_up, Wrong::NoPullUp),
    },
    ContractCheck {
        id: "CHK-GPIO-FLOATING-POS",
        obligation: "OB-GPIO-FLOATING",
        evidence: Evidence::Keeps(floating),
    },
    ContractCheck {
        id: "CHK-GPIO-FLOATING-NEG",
        obligation: "OB-GPIO-FLOATING",
        evidence: Evidence::Refuses(floating, Wrong::FloatsHigh),
    },
    ContractCheck {
        id: "CHK-GPIO-CONFLICT-POS",
        obligation: "OB-GPIO-CONFLICT",
        evidence: Evidence::Keeps(conflict),
    },
    ContractCheck {
        id: "CHK-GPIO-CONFLICT-NEG",
        obligation: "OB-GPIO-CONFLICT",
        evidence: Evidence::Refuses(conflict, Wrong::OutsideWins),
    },
    ContractCheck {
        id: "CHK-GPIO-DS-POS",
        obligation: "OB-GPIO-DS",
        evidence: Evidence::Keeps(strength),
    },
    ContractCheck {
        id: "CHK-GPIO-DS-NEG",
        obligation: "OB-GPIO-DS",
        evidence: Evidence::Refuses(strength, Wrong::StrengthIsLost),
    },
    ContractCheck {
        id: "CHK-GPIO-OUT-XOR-POS",
        obligation: "OB-GPIO-OUT-XOR",
        evidence: Evidence::Keeps(out_xor),
    },
    ContractCheck {
        id: "CHK-GPIO-OUT-XOR-NEG",
        obligation: "OB-GPIO-OUT-XOR",
        evidence: Evidence::Refuses(out_xor, Wrong::InvertsSoftwareOnly),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-POS",
        obligation: "OB-GPIO-IOF",
        evidence: Evidence::Keeps(function_chosen),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-NEG",
        obligation: "OB-GPIO-IOF",
        evidence: Evidence::Refuses(function_chosen, Wrong::FunctionsSwapped),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-MAP-POS",
        obligation: "OB-GPIO-IOF-MAP",
        evidence: Evidence::Keeps(iof_map),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-MAP-NEG",
        obligation: "OB-GPIO-IOF-MAP",
        evidence: Evidence::Refuses(iof_map, Wrong::MapIsShifted),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-NONE-POS",
        obligation: "OB-GPIO-IOF-NONE",
        evidence: Evidence::Keeps(iof_none),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-NONE-NEG",
        obligation: "OB-GPIO-IOF-NONE",
        evidence: Evidence::Refuses(iof_none, Wrong::NobodyDrives),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-REST-POS",
        obligation: "OB-GPIO-IOF-REST",
        evidence: Evidence::Keeps(iof_rest),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-REST-NEG",
        obligation: "OB-GPIO-IOF-REST",
        evidence: Evidence::Refuses(iof_rest, Wrong::FunctionTakesAll),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-SIGNALS-POS",
        obligation: "OB-GPIO-IOF-SIGNALS",
        evidence: Evidence::Keeps(iof_signals),
    },
    ContractCheck {
        id: "CHK-GPIO-IOF-SIGNALS-NEG",
        obligation: "OB-GPIO-IOF-SIGNALS",
        evidence: Evidence::Refuses(iof_signals, Wrong::FunctionNeverListens),
    },
    ContractCheck {
        id: "CHK-GPIO-EDGES-POS",
        obligation: "OB-GPIO-EDGES",
        evidence: Evidence::Keeps(edges),
    },
    ContractCheck {
        id: "CHK-GPIO-EDGES-NEG",
        obligation: "OB-GPIO-EDGES",
        evidence: Evidence::Refuses(edges, Wrong::EdgesSwapped),
    },
    ContractCheck {
        id: "CHK-GPIO-LEVELS-POS",
        obligation: "OB-GPIO-LEVELS",
        evidence: Evidence::Keeps(levels),
    },
    ContractCheck {
        id: "CHK-GPIO-LEVELS-NEG",
        obligation: "OB-GPIO-LEVELS",
        evidence: Evidence::Refuses(levels, Wrong::LevelsNeedAnInput),
    },
    ContractCheck {
        id: "CHK-GPIO-PENDING-ALWAYS-POS",
        obligation: "OB-GPIO-PENDING-ALWAYS",
        evidence: Evidence::Keeps(pending_always),
    },
    ContractCheck {
        id: "CHK-GPIO-PENDING-ALWAYS-NEG",
        obligation: "OB-GPIO-PENDING-ALWAYS",
        evidence: Evidence::Refuses(pending_always, Wrong::PendingNeedsEnable),
    },
    ContractCheck {
        id: "CHK-GPIO-STICKY-POS",
        obligation: "OB-GPIO-STICKY",
        evidence: Evidence::Keeps(sticky),
    },
    ContractCheck {
        id: "CHK-GPIO-STICKY-NEG",
        obligation: "OB-GPIO-STICKY",
        evidence: Evidence::Refuses(sticky, Wrong::AnyWriteClears),
    },
    ContractCheck {
        id: "CHK-GPIO-LEVEL-AGAIN-POS",
        obligation: "OB-GPIO-LEVEL-AGAIN",
        evidence: Evidence::Keeps(level_again),
    },
    ContractCheck {
        id: "CHK-GPIO-LEVEL-AGAIN-NEG",
        obligation: "OB-GPIO-LEVEL-AGAIN",
        evidence: Evidence::Refuses(level_again, Wrong::LevelOnce),
    },
    ContractCheck {
        id: "CHK-GPIO-INTERRUPT-POS",
        obligation: "OB-GPIO-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-GPIO-INTERRUPT-NEG",
        obligation: "OB-GPIO-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::OnlyEdgesInterrupt),
    },
    ContractCheck {
        id: "CHK-GPIO-SYNC-POS",
        obligation: "OB-GPIO-SYNC",
        evidence: Evidence::Keeps(sync),
    },
    ContractCheck {
        id: "CHK-GPIO-SYNC-NEG",
        obligation: "OB-GPIO-SYNC",
        evidence: Evidence::Refuses(sync, Wrong::SeesLate),
    },
    ContractCheck {
        id: "CHK-GPIO-RESET-POS",
        obligation: "OB-GPIO-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-GPIO-RESET-NEG",
        obligation: "OB-GPIO-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsOutputs),
    },
];

const FALL_IE: u64 = 0x20;
const HIGH_IE: u64 = 0x28;
const LOW_IE: u64 = 0x30;
const RISE_IP: u64 = 0x1C;
const FALL_IP: u64 = 0x24;
const HIGH_IP: u64 = 0x2C;
const ALL: u32 = u32::MAX;

fn control(pins: u32, value: u32) -> Control {
    Control { pins, value }
}

/// A function that is an output at these pins, and leaves the other signals to the registers.
fn output(pins: u32, value: u32) -> Function {
    Function {
        output: control(pins, value),
        output_en: control(pins, pins),
        ..Function::default()
    }
}

impl Port {
    fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold a load of 32 bits to one answer.
    fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    /// Hold what the chip drives to these pins at these levels.
    fn drives(&self, pins: u32, value: u32, why: &str) -> Result<(), String> {
        let answer = self.pins();
        held(answer == control(pins, value), || {
            format!("{why}: {answer:x?}")
        })
    }

    fn interrupts_at(&self, wanted: u32, why: &str) -> Result<(), String> {
        let pins = self.interrupts();
        held(pins == wanted, || {
            format!("{why}: {pins:#x}, not {wanted:#x}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    // Pin n of the register n is all that is set, and no pin is let in or driven by it.
    let kept = [DS, RISE_IE, FALL_IE, HIGH_IE, LOW_IE, IOF_SEL, OUT_XOR];
    for (n, offset) in kept.into_iter().enumerate() {
        port.writes(offset, 0x8000_0001 << n)?;
    }
    for (n, offset) in kept.into_iter().enumerate() {
        port.reads(offset, 0x8000_0001 << n, "each register for itself")?;
    }
    port.writes(OUTPUT_VAL, 0x10)?;
    port.writes(OUTPUT_EN, 0x30)?;
    port.drives(0x30, 0x10, "output_val and output_en")?;
    port.writes(PUE, 0x100)?;
    port.writes(INPUT_EN, 0x110)?;
    port.reads(INPUT_VAL, 0x110, "input_val, pue and input_en")?;
    port.reads(RISE_IP, 0x110, "rise_ip")?;
    port.writes(INPUT_EN, 0)?;
    port.reads(FALL_IP, 0x110, "fall_ip")?;
    port.reads(HIGH_IP, 0x110, "high_ip")?;
    port.reads(LOW_IP, ALL, "low_ip")
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (offset, width, failure) in [
        (OUTPUT_EN, B, Failure::AccessFault),
        (OUTPUT_EN, H, Failure::AccessFault),
        (OUTPUT_EN, D, Failure::AccessFault),
        (OUTPUT_EN + 2, W, Failure::Misaligned),
        (OUTPUT_EN + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 1));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.reads(OUTPUT_EN, 0, "nothing was written")
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (round, offset) in [0x44, 0x80, 0xFFC].into_iter().enumerate() {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "there is no register")?;
        let count = port.off_map();
        held(count == 2 * round as u64 + 2, || format!("{count} noted"))?;
    }
    Ok(())
}

fn input_val(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.outside(control(0b11, 0b11));
    port.writes(OUTPUT_VAL, 0b1100)?;
    port.writes(OUTPUT_EN, 0b1100)?;
    port.reads(INPUT_VAL, 0, "no pin is let in")?;
    port.writes(INPUT_EN, 0b0101)?;
    port.reads(INPUT_VAL, 0b0101, "from outside, and what the chip drives")
}

/// The choice: nothing, and noted.
fn input_val_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(INPUT_EN, ALL)?;
    port.writes(INPUT_VAL, 0x55)?;
    port.reads(INPUT_VAL, 0, "the pins have not changed")?;
    held(port.off_map() == 1, || "not noted".into())
}

fn drives_outputs(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(OUTPUT_VAL, 0b0110)?;
    port.drives(0, 0, "no pin is an output")?;
    port.writes(OUTPUT_EN, 0b0011)?;
    port.drives(0b0011, 0b0010, "two are")
}

fn output_val_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(OUTPUT_VAL, 0xA5A5_5A5A)?;
    port.reads(OUTPUT_VAL, 0xA5A5_5A5A, "no pin is an output")?;
    port.writes(OUT_XOR, ALL)?;
    port.writes(OUTPUT_EN, ALL)?;
    port.reads(OUTPUT_VAL, 0xA5A5_5A5A, "all are, and inverted")
}

fn pull_up(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(INPUT_EN, 0b111)?;
    port.outside(control(0b001, 0));
    port.writes(OUTPUT_EN, 0b010)?;
    port.writes(PUE, 0b111)?;
    port.reads(INPUT_VAL, 0b100, "the third alone is not driven")
}

/// The choice: 0.
fn floating(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(INPUT_EN, ALL)?;
    port.reads(INPUT_VAL, 0, "nothing drives a pin")
}

/// The choice: the chip's level counts, and the pin is named.
fn conflict(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(INPUT_EN, 0b111)?;
    port.writes(OUTPUT_VAL, 0b101)?;
    port.writes(OUTPUT_EN, 0b111)?;
    port.outside(control(0b011, 0b011));
    port.reads(INPUT_VAL, 0b101, "the chip's levels")?;
    held(port.fights() == 0b010, || {
        format!("{:#x} fight", port.fights())
    })
}

fn strength(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(OUTPUT_VAL, 0xF0)?;
    port.writes(OUTPUT_EN, ALL)?;
    port.writes(DS, 0x3C)?;
    port.reads(DS, 0x3C, "ds")?;
    port.drives(ALL, 0xF0, "the levels are the same")
}

fn out_xor(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(OUTPUT_VAL, 0b01)?;
    port.writes(OUTPUT_EN, 0b11)?;
    port.function(0, output(ALL, 1 << 16));
    port.writes(IOF_EN, 0b11 << 16)?;
    port.writes(OUT_XOR, 0b11 << 16 | 0b11)?;
    port.drives(0b11 << 16 | 0b11, 1 << 17 | 0b10, "all four are inverted")
}

/// Pins 10, 12 and 13 have both functions.
fn function_chosen(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.function(0, output(ALL, ALL));
    port.function(1, output(ALL, 0));
    port.drives(0, 0, "no pin is given away")?;
    port.writes(IOF_EN, 0b11 << 12)?;
    port.writes(IOF_SEL, 0b01 << 12)?;
    port.drives(0b11 << 12, 0b10 << 12, "pin 12 to IOF1, pin 13 to IOF0")
}

fn iof_map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.function(0, output(ALL, ALL));
    port.function(1, output(ALL, ALL));
    port.writes(IOF_EN, ALL)?;
    let list = |ranges: &[std::ops::RangeInclusive<u32>]| {
        let pins = ranges.iter().cloned().flatten();
        pins.fold(0, |mask, pin| mask | 1_u32 << pin)
    };
    let first = list(&[2..=10, 12..=13, 16..=18, 23..=23, 26..=31]);
    port.drives(first, first, "IOF0")?;
    port.writes(IOF_SEL, ALL)?;
    let second = list(&[0..=3, 10..=13, 19..=22]);
    port.drives(second, second, "IOF1")
}

/// Pin 14 has no function, and pin 0 only the second.
fn iof_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.function(0, output(ALL, 0));
    port.function(1, output(ALL, 0));
    port.writes(OUTPUT_VAL, 1 << 14 | 1)?;
    port.writes(OUTPUT_EN, 1 << 14 | 1)?;
    port.writes(IOF_EN, 1 << 14 | 1)?;
    port.drives(1 << 14 | 1, 1 << 14 | 1, "the registers have them")
}

/// A function that only gives the level.
fn iof_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    let level = Function {
        output: control(ALL, 0b01 << 16),
        ..Function::default()
    };
    port.function(0, level);
    port.writes(OUTPUT_VAL, 0b10 << 16)?;
    port.writes(IOF_EN, 0b11 << 16)?;
    port.drives(0, 0, "output_en still decides")?;
    port.writes(OUTPUT_EN, 0b11 << 16)?;
    port.drives(0b11 << 16, 0b01 << 16, "the level is the function's")
}

/// The choice: what the chip says. Here a serial input, which listens and pulls its pin up.
fn iof_signals(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    let pin = 1 << 16;
    let input = Function {
        output_en: control(pin, 0),
        input_en: control(pin, pin),
        pue: control(pin, pin),
        ..Function::default()
    };
    port.function(0, input);
    port.writes(OUTPUT_EN, pin)?;
    port.reads(INPUT_VAL, 0, "the pin is not given away yet")?;
    port.writes(IOF_EN, pin)?;
    port.drives(0, 0, "it is no output now")?;
    port.reads(INPUT_VAL, pin, "let in and pulled up")
}

fn edges(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.outside(control(0b11, 0b01));
    port.reads(RISE_IP, 0, "behind a closed gate")?;
    port.writes(INPUT_EN, 0b11)?;
    port.reads(RISE_IP, 0b01, "the gate opens")?;
    port.reads(FALL_IP, 0, "no fall yet")?;
    port.outside(control(0b11, 0b10));
    port.reads(RISE_IP, 0b11, "pin 1 rose")?;
    port.reads(FALL_IP, 0b01, "pin 0 fell")
}

fn levels(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.reads(HIGH_IP, 0, "after a reset")?;
    port.reads(LOW_IP, ALL, "after a reset")?;
    port.outside(control(0b11, 0b01));
    port.writes(INPUT_EN, 0b11)?;
    port.writes(LOW_IP, ALL)?;
    port.reads(HIGH_IP, 0b01, "one pin is high")?;
    port.reads(LOW_IP, !0b01, "all others are low")
}

fn pending_always(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(PUE, 1)?;
    port.writes(INPUT_EN, 1)?;
    port.writes(PUE, 0)?;
    port.interrupts_at(0, "nothing is enabled")?;
    for offset in [RISE_IP, FALL_IP, HIGH_IP] {
        port.reads(offset, 1, "pending all the same")?;
    }
    Ok(())
}

fn sticky(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(PUE, 0b11)?;
    port.writes(INPUT_EN, 0b11)?;
    port.writes(PUE, 0)?;
    for offset in [RISE_IP, FALL_IP, HIGH_IP] {
        port.reads(offset, 0b11, "both pins were high and are low")?;
        port.writes(offset, 0)?;
        port.reads(offset, 0b11, "a 0 leaves them")?;
        port.writes(offset, 0b01)?;
        port.reads(offset, 0b10, "a 1 clears one")?;
    }
    Ok(())
}

fn level_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(PUE, 1)?;
    port.writes(INPUT_EN, 1)?;
    port.writes(HIGH_IP, 1)?;
    port.reads(HIGH_IP, 1, "the pin is still high")?;
    port.writes(PUE, 0)?;
    port.writes(HIGH_IP, 1)?;
    port.reads(HIGH_IP, 0, "now it is not")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(PUE, 0b0110)?;
    port.writes(INPUT_EN, 0b0111)?;
    port.writes(PUE, 0b0100)?;
    // Pin 0 is low, pin 1 rose and fell, pin 2 is high.
    for (offset, enabled, wanted) in [
        (RISE_IE, 0b0010, 0b0010),
        (FALL_IE, 0b0111, 0b0010),
        (HIGH_IE, 0b0101, 0b0100),
        (LOW_IE, 0b0001, 0b0001),
    ] {
        port.writes(offset, enabled)?;
        port.interrupts_at(wanted, "one kind alone")?;
        port.writes(offset, 0)?;
        port.interrupts_at(0, "none")?;
    }
    port.writes(RISE_IE, 0b0010)?;
    port.writes(LOW_IE, 0b0001)?;
    port.interrupts_at(0b0011, "a line for each pin")
}

/// The choice: at once, and no pulse is too short.
fn sync(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(INPUT_EN, 1)?;
    port.outside(control(1, 1));
    port.reads(INPUT_VAL, 1, "seen at once")?;
    port.outside(control(1, 0));
    port.reads(INPUT_VAL, 0, "gone at once")?;
    port.reads(HIGH_IP, 1, "and it was seen")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for _ in 0..2 {
        for offset in (INPUT_VAL..=OUT_XOR).step_by(4) {
            let wanted = if offset == LOW_IP { ALL } else { 0 };
            port.reads(offset, wanted, "after a reset")?;
        }
        port.drives(0, 0, "after a reset")?;
        for offset in (INPUT_EN..=OUT_XOR).step_by(4) {
            port.writes(offset, ALL)?;
        }
        port.reset();
    }
    Ok(())
}

#[test]
fn the_registry_realizes_every_declared_check() {
    let contract =
        include_str!("../../../../profiles/sifive-gpio-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    assert_eq!(CHECKS.len(), 50);
}

#[test]
fn every_check_keeps_the_model_and_refuses_its_wrong_block() {
    run(CHECKS);
}
