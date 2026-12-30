//! The contract checks of the external interrupts, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-EXINT-MAP-POS",
        obligation: "OB-EXINT-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-EXINT-MAP-NEG",
        obligation: "OB-EXINT-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-EXINT-ONE-BIT-POS",
        obligation: "OB-EXINT-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-EXINT-ONE-BIT-NEG",
        obligation: "OB-EXINT-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::Bus(Fault::SingleBitsWriteAll)),
    },
    ContractCheck {
        id: "CHK-EXINT-ABSENT-BITS-POS",
        obligation: "OB-EXINT-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-EXINT-ABSENT-BITS-NEG",
        obligation: "OB-EXINT-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-EXINT-LEVEL-POS",
        obligation: "OB-EXINT-LEVEL",
        evidence: Evidence::Keeps(level),
    },
    ContractCheck {
        id: "CHK-EXINT-LEVEL-NEG",
        obligation: "OB-EXINT-LEVEL",
        evidence: Evidence::Refuses(level, Wrong::HighAsks),
    },
    ContractCheck {
        id: "CHK-EXINT-LEVEL-FLAG-POS",
        obligation: "OB-EXINT-LEVEL-FLAG",
        evidence: Evidence::Keeps(level_flag),
    },
    ContractCheck {
        id: "CHK-EXINT-LEVEL-FLAG-NEG",
        obligation: "OB-EXINT-LEVEL-FLAG",
        evidence: Evidence::Refuses(level_flag, Wrong::LevelsSetTheFlag),
    },
    ContractCheck {
        id: "CHK-EXINT-ANY-POS",
        obligation: "OB-EXINT-ANY",
        evidence: Evidence::Keeps(any),
    },
    ContractCheck {
        id: "CHK-EXINT-ANY-NEG",
        obligation: "OB-EXINT-ANY",
        evidence: Evidence::Refuses(any, Wrong::AnyIsRising),
    },
    ContractCheck {
        id: "CHK-EXINT-FALLING-POS",
        obligation: "OB-EXINT-FALLING",
        evidence: Evidence::Keeps(falling),
    },
    ContractCheck {
        id: "CHK-EXINT-FALLING-NEG",
        obligation: "OB-EXINT-FALLING",
        evidence: Evidence::Refuses(falling, Wrong::FallingIsAny),
    },
    ContractCheck {
        id: "CHK-EXINT-RISING-POS",
        obligation: "OB-EXINT-RISING",
        evidence: Evidence::Keeps(rising),
    },
    ContractCheck {
        id: "CHK-EXINT-RISING-NEG",
        obligation: "OB-EXINT-RISING",
        evidence: Evidence::Refuses(rising, Wrong::RisingIsFalling),
    },
    ContractCheck {
        id: "CHK-EXINT-PULSE-POS",
        obligation: "OB-EXINT-PULSE",
        evidence: Evidence::Keeps(pulse),
    },
    ContractCheck {
        id: "CHK-EXINT-PULSE-NEG",
        obligation: "OB-EXINT-PULSE",
        evidence: Evidence::Refuses(pulse, Wrong::NeedsALongerPulse),
    },
    ContractCheck {
        id: "CHK-EXINT-SHORT-PULSE-POS",
        obligation: "OB-EXINT-SHORT-PULSE",
        evidence: Evidence::Keeps(short_pulse),
    },
    ContractCheck {
        id: "CHK-EXINT-SHORT-PULSE-NEG",
        obligation: "OB-EXINT-SHORT-PULSE",
        evidence: Evidence::Refuses(short_pulse, Wrong::SeesShortPulses),
    },
    ContractCheck {
        id: "CHK-EXINT-EDGE-TIME-POS",
        obligation: "OB-EXINT-EDGE-TIME",
        evidence: Evidence::Keeps(edge_time),
    },
    ContractCheck {
        id: "CHK-EXINT-EDGE-TIME-NEG",
        obligation: "OB-EXINT-EDGE-TIME",
        evidence: Evidence::Refuses(edge_time, Wrong::EdgesComeLate),
    },
    ContractCheck {
        id: "CHK-EXINT-ENABLE-POS",
        obligation: "OB-EXINT-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-EXINT-ENABLE-NEG",
        obligation: "OB-EXINT-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::LinesNeedNoEnable),
    },
    ContractCheck {
        id: "CHK-EXINT-REMEMBER-POS",
        obligation: "OB-EXINT-REMEMBER",
        evidence: Evidence::Keeps(remember),
    },
    ContractCheck {
        id: "CHK-EXINT-REMEMBER-NEG",
        obligation: "OB-EXINT-REMEMBER",
        evidence: Evidence::Refuses(remember, Wrong::ForgetsWhatIsOff),
    },
    ContractCheck {
        id: "CHK-EXINT-CLEAR-POS",
        obligation: "OB-EXINT-CLEAR",
        evidence: Evidence::Keeps(clear),
    },
    ContractCheck {
        id: "CHK-EXINT-CLEAR-NEG",
        obligation: "OB-EXINT-CLEAR",
        evidence: Evidence::Refuses(clear, Wrong::ZerosClear),
    },
    ContractCheck {
        id: "CHK-EXINT-TAKEN-POS",
        obligation: "OB-EXINT-TAKEN",
        evidence: Evidence::Keeps(taken),
    },
    ContractCheck {
        id: "CHK-EXINT-TAKEN-NEG",
        obligation: "OB-EXINT-TAKEN",
        evidence: Evidence::Refuses(taken, Wrong::TakingLeavesTheFlag),
    },
    ContractCheck {
        id: "CHK-EXINT-SET-AND-CLEAR-POS",
        obligation: "OB-EXINT-SET-AND-CLEAR",
        evidence: Evidence::Keeps(set_and_clear),
    },
    ContractCheck {
        id: "CHK-EXINT-SET-AND-CLEAR-NEG",
        obligation: "OB-EXINT-SET-AND-CLEAR",
        evidence: Evidence::Refuses(set_and_clear, Wrong::ClearingWins),
    },
    ContractCheck {
        id: "CHK-EXINT-SENSE-CHANGE-POS",
        obligation: "OB-EXINT-SENSE-CHANGE",
        evidence: Evidence::Keeps(sense_change),
    },
    ContractCheck {
        id: "CHK-EXINT-SENSE-CHANGE-NEG",
        obligation: "OB-EXINT-SENSE-CHANGE",
        evidence: Evidence::Refuses(sense_change, Wrong::SwitchingSetsTheFlag),
    },
    ContractCheck {
        id: "CHK-EXINT-GROUPS-POS",
        obligation: "OB-EXINT-GROUPS",
        evidence: Evidence::Keeps(groups),
    },
    ContractCheck {
        id: "CHK-EXINT-GROUPS-NEG",
        obligation: "OB-EXINT-GROUPS",
        evidence: Evidence::Refuses(groups, Wrong::GroupsExchanged),
    },
    ContractCheck {
        id: "CHK-EXINT-CHANGE-POS",
        obligation: "OB-EXINT-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-EXINT-CHANGE-NEG",
        obligation: "OB-EXINT-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::OnlyRisingPins),
    },
    ContractCheck {
        id: "CHK-EXINT-MASK-POS",
        obligation: "OB-EXINT-MASK",
        evidence: Evidence::Keeps(mask),
    },
    ContractCheck {
        id: "CHK-EXINT-MASK-NEG",
        obligation: "OB-EXINT-MASK",
        evidence: Evidence::Refuses(mask, Wrong::MasksDoNothing),
    },
    ContractCheck {
        id: "CHK-EXINT-CHANGE-ENABLE-POS",
        obligation: "OB-EXINT-CHANGE-ENABLE",
        evidence: Evidence::Keeps(change_enable),
    },
    ContractCheck {
        id: "CHK-EXINT-CHANGE-ENABLE-NEG",
        obligation: "OB-EXINT-CHANGE-ENABLE",
        evidence: Evidence::Refuses(change_enable, Wrong::GroupsNeedNoEnable),
    },
    ContractCheck {
        id: "CHK-EXINT-CHANGE-TIME-POS",
        obligation: "OB-EXINT-CHANGE-TIME",
        evidence: Evidence::Keeps(change_time),
    },
    ContractCheck {
        id: "CHK-EXINT-CHANGE-TIME-NEG",
        obligation: "OB-EXINT-CHANGE-TIME",
        evidence: Evidence::Refuses(change_time, Wrong::ChangesComeAtOnce),
    },
    ContractCheck {
        id: "CHK-EXINT-WAKE-POS",
        obligation: "OB-EXINT-WAKE",
        evidence: Evidence::Keeps(wake),
    },
    ContractCheck {
        id: "CHK-EXINT-WAKE-NEG",
        obligation: "OB-EXINT-WAKE",
        evidence: Evidence::Refuses(wake, Wrong::NeedsAClockToWake),
    },
    ContractCheck {
        id: "CHK-EXINT-WAKE-LOST-POS",
        obligation: "OB-EXINT-WAKE-LOST",
        evidence: Evidence::Keeps(wake_lost),
    },
    ContractCheck {
        id: "CHK-EXINT-WAKE-LOST-NEG",
        obligation: "OB-EXINT-WAKE-LOST",
        evidence: Evidence::Refuses(wake_lost, Wrong::RemembersTheLevel),
    },
    ContractCheck {
        id: "CHK-EXINT-WAKE-EDGE-POS",
        obligation: "OB-EXINT-WAKE-EDGE",
        evidence: Evidence::Keeps(wake_edge),
    },
    ContractCheck {
        id: "CHK-EXINT-WAKE-EDGE-NEG",
        obligation: "OB-EXINT-WAKE-EDGE",
        evidence: Evidence::Refuses(wake_edge, Wrong::EdgesWakeNobody),
    },
    ContractCheck {
        id: "CHK-EXINT-HALFWAY-POS",
        obligation: "OB-EXINT-HALFWAY",
        evidence: Evidence::Keeps(halfway),
    },
    ContractCheck {
        id: "CHK-EXINT-HALFWAY-NEG",
        obligation: "OB-EXINT-HALFWAY",
        evidence: Evidence::Refuses(halfway, Wrong::HalfwayIsLost),
    },
    ContractCheck {
        id: "CHK-EXINT-RESET-POS",
        obligation: "OB-EXINT-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-EXINT-RESET-NEG",
        obligation: "OB-EXINT-RESET",
        evidence: Evidence::Refuses(reset, Wrong::KeepsTheMasks),
    },
];

const PCMSK1: u16 = PCMSK0 + 1;

impl Bench {
    /// Everything enabled, with the lines watched for `sense` and all pins of all groups chosen.
    fn ready(wrong: Option<Wrong>, sense: u8) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.store(EICRA, sense)?;
        bench.store(EIMSK, 0b11)?;
        bench.store(PCICR, 0b111)?;
        for mask in PCMSK0..=PCMSK2 {
            bench.store(mask, 0xFF)?;
        }
        Ok(bench)
    }

    /// The lines stand like this from now on, and all other pins are low.
    fn lines(&mut self, lines: u8) {
        self.block.connect(Pins {
            lines,
            groups: [0; GROUPS],
        });
    }

    /// The pins of the groups stand like this, and the lines are low.
    fn groups(&mut self, groups: [u8; GROUPS]) {
        self.block.connect(Pins { lines: 0, groups });
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle());
    }

    /// Hold the interrupts that are asked for to what they have to be.
    fn asks(&self, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.block.requests();
        held(found == wanted, || {
            format!("{why}: {found:#07b} asks, not {wanted:#07b}")
        })
    }

    /// And those that wake the chip.
    fn wakes(&self, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.block.wakes();
        held(found == wanted, || {
            format!("{why}: {found:#07b} wakes, not {wanted:#07b}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let registers = [
        (0x3D, 0x01),
        (0x68, 0x05),
        (0x69, 0x0A),
        (0x6B, 0x11),
        (0x6C, 0x22),
        (0x6D, 0x44),
    ];
    for (at, value) in registers {
        bench.store(at, value)?;
    }
    // One line and one group move.
    bench.lines(0b10);
    bench.cycles(2);
    bench.groups([0, 0, 0x04]);
    bench.cycles(3);
    for (at, value) in registers {
        bench.reads(at, value, "what was written")?;
    }
    bench.reads(0x3C, 0b10, "the flag of INT1")?;
    bench.reads(0x3B, 0b100, "the flag of the third group")?;
    bench.asks(0b10000, "INT0 is not enabled for an edge")
}

fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.lines(0b11);
    bench.cycles(1);
    bench.set_bit(EIFR, 0, true)?;
    bench.reads(EIFR, 0b10, "SBI clears one flag")?;
    bench.set_bit(EIFR, 1, false)?;
    bench.reads(EIFR, 0b10, "CBI clears none")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0)?;
    bench.lines(0b10);
    bench.asks(0b01, "INT0 is low")?;
    bench.block.taken(0b01);
    bench.cycles(3);
    bench.asks(0b01, "after it was taken")?;
    bench.lines(0b11);
    bench.asks(0, "high")
}

fn level_flag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.lines(0b11);
    bench.cycles(1);
    bench.reads(EIFR, 0b11, "two edges")?;
    bench.store(EICRA, 0b0100)?;
    bench.reads(EIFR, 0b10, "INT0 is watched for its level")?;
    bench.lines(0b10);
    bench.cycles(2);
    bench.reads(EIFR, 0b10, "and is low")
}

/// Both lines, up and down, each time with the flags that are set.
fn edges(wrong: Option<Wrong>, sense: u8, up: u8, down: u8) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, sense)?;
    for _ in 0..2 {
        bench.lines(0b11);
        bench.cycles(1);
        bench.reads(EIFR, up, "up")?;
        bench.store(EIFR, 0b11)?;
        bench.cycles(1);
        bench.reads(EIFR, 0, "high")?;
        bench.lines(0);
        bench.cycles(1);
        bench.reads(EIFR, down, "down")?;
        bench.store(EIFR, 0b11)?;
        bench.cycles(1);
        bench.reads(EIFR, 0, "low")?;
    }
    Ok(())
}

fn any(wrong: Option<Wrong>) -> Result<(), String> {
    edges(wrong, 0b0101, 0b11, 0b11)
}

fn falling(wrong: Option<Wrong>) -> Result<(), String> {
    edges(wrong, 0b1010, 0, 0b11)
}

fn rising(wrong: Option<Wrong>) -> Result<(), String> {
    edges(wrong, 0b1111, 0b11, 0)
}

/// A pulse that is a little longer than a cycle may be sampled once only.
fn pulse(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b1011)?;
    bench.lines(0b11);
    bench.cycles(1);
    bench.lines(0);
    bench.cycles(2);
    bench.reads(EIFR, 0b11, "INT0 has the first edge, INT1 the second")
}

/// The choice: it is seen if the clock samples it.
fn short_pulse(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.block.connect(Pins {
        lines: 0b01,
        groups: [1, 0, 0],
    });
    bench.lines(0);
    bench.cycles(4);
    bench.reads(EIFR, 0, "the line")?;
    bench.reads(PCIFR, 0, "the pin")
}

/// The choice: with the end of the same cycle.
fn edge_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.lines(0b01);
    bench.reads(EIFR, 0, "at once")?;
    bench.cycles(1);
    bench.reads(EIFR, 0b01, "after the cycle")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0001)?;
    bench.store(EIMSK, 0)?;
    bench.lines(0b01);
    bench.cycles(1);
    bench.asks(0, "nothing is enabled")?;
    bench.store(EIMSK, 0b01)?;
    bench.asks(0b01, "INT0 is")?;
    bench.store(EIMSK, 0b10)?;
    bench.asks(0b10, "INT1 is, which is low")
}

fn remember(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.store(EIMSK, 0)?;
    bench.lines(0b10);
    bench.cycles(5);
    bench.reads(EIFR, 0b10, "the flag")?;
    bench.store(EIMSK, 0b11)?;
    bench.asks(0b10, "once it is enabled")
}

fn clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.block.connect(Pins {
        lines: 0b11,
        groups: [1, 1, 0],
    });
    bench.cycles(3);
    bench.store(EIFR, 0b01)?;
    bench.reads(EIFR, 0b10, "INT0 is cleared")?;
    bench.store(PCIFR, 0b10)?;
    bench.reads(PCIFR, 0b01, "the second group is cleared")
}

fn taken(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.block.connect(Pins {
        lines: 0b11,
        groups: [1, 1, 1],
    });
    bench.cycles(3);
    for (interrupt, lines, groups) in [
        (0b1, 0b10, 0b111),
        (0b1000, 0b10, 0b101),
        (0b10, 0, 0b101),
        (0b10000, 0, 0b001),
    ] {
        bench.block.taken(interrupt);
        bench.reads(EIFR, lines, "the lines")?;
        bench.reads(PCIFR, groups, "the groups")?;
        bench.asks(lines | groups << 2, "what is left")?;
    }
    Ok(())
}

/// The choice: it is set.
fn set_and_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.lines(0b01);
    bench.store(EIFR, 0b01)?;
    bench.cycles(1);
    bench.reads(EIFR, 0b01, "the line")?;
    bench.groups([1, 0, 0]);
    bench.cycles(2);
    bench.store(PCIFR, 0b001)?;
    bench.cycles(1);
    bench.reads(PCIFR, 0b001, "the group")
}

/// The choice: it sets none.
fn sense_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0)?;
    bench.lines(0b01);
    bench.cycles(1);
    for sense in 0..16 {
        bench.store(EICRA, sense)?;
        bench.cycles(1);
        bench.reads(EIFR, 0, "nothing has moved")?;
    }
    Ok(())
}

fn groups(wrong: Option<Wrong>) -> Result<(), String> {
    for group in 0..GROUPS {
        let mut bench = Bench::ready(wrong, 0b0101)?;
        for mask in 0..GROUPS {
            bench.store(PCMSK0 + mask as u16, if mask == group { 0x10 } else { 0 })?;
        }
        bench.groups([0x10; GROUPS]);
        bench.cycles(3);
        bench.reads(PCIFR, 1 << group, "the mask of one group")?;
        let mut bench = Bench::ready(wrong, 0b0101)?;
        let mut pins = [0; GROUPS];
        pins[group] = 0x20;
        bench.groups(pins);
        bench.cycles(3);
        bench.asks(0b100 << group, "a pin of one group")?;
    }
    Ok(())
}

fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    for pin in 0..8 {
        for (pins, way) in [(1 << pin, "up"), (0, "down")] {
            bench.groups([pins, 0, 0]);
            bench.cycles(3);
            bench.reads(PCIFR, 0b001, way)?;
            bench.store(PCIFR, 0b111)?;
        }
    }
    Ok(())
}

fn mask(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.store(PCMSK0, 0xFE)?;
    bench.store(PCMSK1, 0)?;
    bench.groups([0x01, 0x7F, 0]);
    bench.cycles(4);
    bench.reads(PCIFR, 0, "none of them is chosen")?;
    bench.groups([0x81, 0, 0]);
    bench.cycles(4);
    bench.reads(PCIFR, 0b001, "one is")
}

fn change_enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.store(PCICR, 0b010)?;
    bench.groups([1; GROUPS]);
    bench.cycles(3);
    bench.reads(PCIFR, 0b111, "the flags")?;
    bench.asks(0b01000, "one is enabled")
}

fn change_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.groups([1, 0, 0]);
    for flag in [0, 0, 1, 1] {
        bench.cycles(1);
        bench.reads(PCIFR, flag, "one edge after the other")?;
    }
    Ok(())
}

fn wake(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0)?;
    bench.store(PCMSK2, 0x0F)?;
    bench.lines(0b11);
    bench.cycles(4);
    bench.wakes(0, "nothing happens")?;
    bench.lines(0b01);
    bench.wakes(0b10, "INT1 is low")?;
    bench.block.connect(Pins {
        lines: 0b11,
        groups: [0, 0, 0x18],
    });
    bench.wakes(0b10000, "a pin has changed")?;
    bench.store(PCICR, 0b011)?;
    bench.wakes(0, "its group is off")
}

fn wake_lost(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0)?;
    bench.lines(0b11);
    bench.cycles(1);
    bench.lines(0b10);
    bench.wakes(0b01, "INT0 is low")?;
    bench.lines(0b11);
    bench.asks(0, "and high again")?;
    bench.cycles(4);
    bench.asks(0, "with a clock")
}

/// The choice: it does.
fn wake_edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b1011)?;
    bench.wakes(0, "both are low")?;
    bench.lines(0b11);
    bench.wakes(0b01, "INT0 waits for this edge")?;
    bench.cycles(1);
    bench.asks(0b01, "and has it once the clock runs")
}

/// The choice: it does.
fn halfway(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.groups([0, 0x40, 0]);
    for why in [
        "before the clock has seen it",
        "after one cycle",
        "after two",
        "with the flag",
    ] {
        bench.wakes(0b01000, why)?;
        bench.cycles(1);
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::ready(wrong, 0b0101)?;
    bench.block.connect(Pins {
        lines: 0b11,
        groups: [0x55; GROUPS],
    });
    bench.cycles(3);
    bench.block.reset();
    for at in [PCIFR, EIFR, EIMSK, PCICR, EICRA, PCMSK0, PCMSK1, PCMSK2] {
        bench.reads(at, 0, "after a reset")?;
    }
    bench.asks(0, "nothing asks")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-exint-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
