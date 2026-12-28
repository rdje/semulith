//! The contract checks of the memory that is programmed once, realized (`MCU-FE310.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the memories that each break one of the
//! contract's 28 obligations.
//!
//! Seventeen obligations record what the manual leaves open. Their examinations hold the model to its own
//! choice, which is not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-OTP-MAP-POS",
        obligation: "OB-OTP-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-OTP-MAP-NEG",
        obligation: "OB-OTP-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersReversed),
    },
    ContractCheck {
        id: "CHK-OTP-ACCESS-OTHER-POS",
        obligation: "OB-OTP-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-OTP-ACCESS-OTHER-NEG",
        obligation: "OB-OTP-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-OTP-RESERVED-POS",
        obligation: "OB-OTP-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-OTP-RESERVED-NEG",
        obligation: "OB-OTP-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-OTP-RESERVED-BITS-POS",
        obligation: "OB-OTP-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-OTP-RESERVED-BITS-NEG",
        obligation: "OB-OTP-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::KeepsReservedBits),
    },
    ContractCheck {
        id: "CHK-OTP-FIELDS-POS",
        obligation: "OB-OTP-FIELDS",
        evidence: Evidence::Keeps(fields),
    },
    ContractCheck {
        id: "CHK-OTP-FIELDS-NEG",
        obligation: "OB-OTP-FIELDS",
        evidence: Evidence::Refuses(fields, Wrong::RegistersHaveEightBits),
    },
    ContractCheck {
        id: "CHK-OTP-RESET-POS",
        obligation: "OB-OTP-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-OTP-RESET-NEG",
        obligation: "OB-OTP-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetsRsctrlToZero),
    },
    ContractCheck {
        id: "CHK-OTP-RESET-KEPT-POS",
        obligation: "OB-OTP-RESET-KEPT",
        evidence: Evidence::Keeps(reset_kept),
    },
    ContractCheck {
        id: "CHK-OTP-RESET-KEPT-NEG",
        obligation: "OB-OTP-RESET-KEPT",
        evidence: Evidence::Refuses(reset_kept, Wrong::ResetLeavesTheRest),
    },
    ContractCheck {
        id: "CHK-OTP-MEMORY-KEPT-POS",
        obligation: "OB-OTP-MEMORY-KEPT",
        evidence: Evidence::Keeps(memory_kept),
    },
    ContractCheck {
        id: "CHK-OTP-MEMORY-KEPT-NEG",
        obligation: "OB-OTP-MEMORY-KEPT",
        evidence: Evidence::Refuses(memory_kept, Wrong::ResetClearsTheMemory),
    },
    ContractCheck {
        id: "CHK-OTP-EMPTY-POS",
        obligation: "OB-OTP-EMPTY",
        evidence: Evidence::Keeps(empty),
    },
    ContractCheck {
        id: "CHK-OTP-EMPTY-NEG",
        obligation: "OB-OTP-EMPTY",
        evidence: Evidence::Refuses(empty, Wrong::EmptyIsOnes),
    },
    ContractCheck {
        id: "CHK-OTP-WINDOW-POS",
        obligation: "OB-OTP-WINDOW",
        evidence: Evidence::Keeps(window),
    },
    ContractCheck {
        id: "CHK-OTP-WINDOW-NEG",
        obligation: "OB-OTP-WINDOW",
        evidence: Evidence::Refuses(window, Wrong::HighestByteFirst),
    },
    ContractCheck {
        id: "CHK-OTP-WINDOW-WIDTH-POS",
        obligation: "OB-OTP-WINDOW-WIDTH",
        evidence: Evidence::Keeps(window_width),
    },
    ContractCheck {
        id: "CHK-OTP-WINDOW-WIDTH-NEG",
        obligation: "OB-OTP-WINDOW-WIDTH",
        evidence: Evidence::Refuses(window_width, Wrong::AnswersEightBytes),
    },
    ContractCheck {
        id: "CHK-OTP-LOCK-POS",
        obligation: "OB-OTP-LOCK",
        evidence: Evidence::Keeps(lock),
    },
    ContractCheck {
        id: "CHK-OTP-LOCK-NEG",
        obligation: "OB-OTP-LOCK",
        evidence: Evidence::Refuses(lock, Wrong::LockDoesNothing),
    },
    ContractCheck {
        id: "CHK-OTP-LOCK-TAKE-POS",
        obligation: "OB-OTP-LOCK-TAKE",
        evidence: Evidence::Keeps(lock_take),
    },
    ContractCheck {
        id: "CHK-OTP-LOCK-TAKE-NEG",
        obligation: "OB-OTP-LOCK-TAKE",
        evidence: Evidence::Refuses(lock_take, Wrong::LockIsAlwaysTaken),
    },
    ContractCheck {
        id: "CHK-OTP-LOCK-CLEAR-POS",
        obligation: "OB-OTP-LOCK-CLEAR",
        evidence: Evidence::Keeps(lock_clear),
    },
    ContractCheck {
        id: "CHK-OTP-LOCK-CLEAR-NEG",
        obligation: "OB-OTP-LOCK-CLEAR",
        evidence: Evidence::Refuses(lock_clear, Wrong::LockStays),
    },
    ContractCheck {
        id: "CHK-OTP-UNLOCKED-POS",
        obligation: "OB-OTP-UNLOCKED",
        evidence: Evidence::Keeps(unlocked),
    },
    ContractCheck {
        id: "CHK-OTP-UNLOCKED-NEG",
        obligation: "OB-OTP-UNLOCKED",
        evidence: Evidence::Refuses(unlocked, Wrong::NeedsNoLock),
    },
    ContractCheck {
        id: "CHK-OTP-RSCTRL-POS",
        obligation: "OB-OTP-RSCTRL",
        evidence: Evidence::Keeps(rsctrl),
    },
    ContractCheck {
        id: "CHK-OTP-RSCTRL-NEG",
        obligation: "OB-OTP-RSCTRL",
        evidence: Evidence::Refuses(rsctrl, Wrong::PhasesAreDoubled),
    },
    ContractCheck {
        id: "CHK-OTP-WORD-POS",
        obligation: "OB-OTP-WORD",
        evidence: Evidence::Keeps(word),
    },
    ContractCheck {
        id: "CHK-OTP-WORD-NEG",
        obligation: "OB-OTP-WORD",
        evidence: Evidence::Refuses(word, Wrong::AddressCountsBytes),
    },
    ContractCheck {
        id: "CHK-OTP-Q-POS",
        obligation: "OB-OTP-Q",
        evidence: Evidence::Keeps(q),
    },
    ContractCheck {
        id: "CHK-OTP-Q-NEG",
        obligation: "OB-OTP-Q",
        evidence: Evidence::Refuses(q, Wrong::QNeedsOe),
    },
    ContractCheck {
        id: "CHK-OTP-Q-WRITE-POS",
        obligation: "OB-OTP-Q-WRITE",
        evidence: Evidence::Keeps(q_write),
    },
    ContractCheck {
        id: "CHK-OTP-Q-WRITE-NEG",
        obligation: "OB-OTP-Q-WRITE",
        evidence: Evidence::Refuses(q_write, Wrong::QKeepsWrites),
    },
    ContractCheck {
        id: "CHK-OTP-SIGNALS-POS",
        obligation: "OB-OTP-SIGNALS",
        evidence: Evidence::Keeps(signals),
    },
    ContractCheck {
        id: "CHK-OTP-SIGNALS-NEG",
        obligation: "OB-OTP-SIGNALS",
        evidence: Evidence::Refuses(signals, Wrong::NeedsSel),
    },
    ContractCheck {
        id: "CHK-OTP-PROGRAM-POS",
        obligation: "OB-OTP-PROGRAM",
        evidence: Evidence::Keeps(program),
    },
    ContractCheck {
        id: "CHK-OTP-PROGRAM-NEG",
        obligation: "OB-OTP-PROGRAM",
        evidence: Evidence::Refuses(program, Wrong::ProgramsNothing),
    },
    ContractCheck {
        id: "CHK-OTP-ONE-BIT-POS",
        obligation: "OB-OTP-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-OTP-ONE-BIT-NEG",
        obligation: "OB-OTP-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::ProgramsSeveralBits),
    },
    ContractCheck {
        id: "CHK-OTP-ONLY-ONES-POS",
        obligation: "OB-OTP-ONLY-ONES",
        evidence: Evidence::Keeps(only_ones),
    },
    ContractCheck {
        id: "CHK-OTP-ONLY-ONES-NEG",
        obligation: "OB-OTP-ONLY-ONES",
        evidence: Evidence::Refuses(only_ones, Wrong::OverwritesTheWord),
    },
    ContractCheck {
        id: "CHK-OTP-PULSE-SHORT-POS",
        obligation: "OB-OTP-PULSE-SHORT",
        evidence: Evidence::Keeps(pulse_short),
    },
    ContractCheck {
        id: "CHK-OTP-PULSE-SHORT-NEG",
        obligation: "OB-OTP-PULSE-SHORT",
        evidence: Evidence::Refuses(pulse_short, Wrong::AnyPulseIsEnough),
    },
    ContractCheck {
        id: "CHK-OTP-VOLTAGES-POS",
        obligation: "OB-OTP-VOLTAGES",
        evidence: Evidence::Keeps(voltages),
    },
    ContractCheck {
        id: "CHK-OTP-VOLTAGES-NEG",
        obligation: "OB-OTP-VOLTAGES",
        evidence: Evidence::Refuses(voltages, Wrong::NeedsNoVoltages),
    },
    ContractCheck {
        id: "CHK-OTP-UNSTEADY-POS",
        obligation: "OB-OTP-UNSTEADY",
        evidence: Evidence::Keeps(unsteady),
    },
    ContractCheck {
        id: "CHK-OTP-UNSTEADY-NEG",
        obligation: "OB-OTP-UNSTEADY",
        evidence: Evidence::Refuses(unsteady, Wrong::TakesTheLastAddress),
    },
    ContractCheck {
        id: "CHK-OTP-CLOCK-RANGE-POS",
        obligation: "OB-OTP-CLOCK-RANGE",
        evidence: Evidence::Keeps(clock_range),
    },
    ContractCheck {
        id: "CHK-OTP-CLOCK-RANGE-NEG",
        obligation: "OB-OTP-CLOCK-RANGE",
        evidence: Evidence::Refuses(clock_range, Wrong::AnyClockIsRight),
    },
    ContractCheck {
        id: "CHK-OTP-MARGIN-POS",
        obligation: "OB-OTP-MARGIN",
        evidence: Evidence::Keeps(margin),
    },
    ContractCheck {
        id: "CHK-OTP-MARGIN-NEG",
        obligation: "OB-OTP-MARGIN",
        evidence: Evidence::Refuses(margin, Wrong::MarginLosesTheHighestBit),
    },
];

const ALL: u32 = u32::MAX;
/// 16 MHz: 20 us are 320 cycles, and 50 us are 800.
const HZ: u64 = 16_000_000;
const WAIT: u64 = 320;
const ENOUGH: u64 = 800;

/// The words 0 to 3 of a memory that has something.
const CONTENT: [u8; 16] = [
    0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0x10, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC, 0xFE,
];

impl Port {
    /// A memory that nobody has programmed, with the lock taken and the voltages set.
    fn ready(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::new(&[], wrong);
        port.sets(&[(LOCK, 1), (MRR, 4), (MPP, 0), (VPPEN, 0)])?;
        port.advance(WAIT, HZ);
        Ok(port)
    }

    fn sets(&mut self, settings: &[(u64, u32)]) -> Result<(), String> {
        settings
            .iter()
            .try_for_each(|(offset, data)| self.writes(*offset, *data))
    }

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

    fn shows(
        &mut self,
        offset: u64,
        width: AccessWidth,
        wanted: u64,
        why: &str,
    ) -> Result<(), String> {
        let answer = self.read(offset, width);
        held(answer == Ok(wanted), || {
            format!("{why}: {offset:#x} shows {answer:x?}, not {wanted:#x}")
        })
    }

    /// The clock of the memory is high for so many cycles, with these bits at this place.
    fn pulse(&mut self, place: u32, bits: u32, cycles: u64) -> Result<(), String> {
        self.sets(&[(A, place), (D, bits), (CK, 1)])?;
        self.advance(cycles, HZ);
        self.writes(CK, 0)
    }

    /// Hold the word at a place to its bits.
    fn has(&mut self, place: u32, wanted: u32, why: &str) -> Result<(), String> {
        self.writes(A, place)?;
        self.reads(Q, wanted, why)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    let values =
        [CK, OE, SEL, WE, MR, MRR, MPP, VRREN, VPPEN, A, D, RSCTRL].map(|at| (at, at as u32));
    port.sets(&values)?;
    port.sets(&[(LOCK, 1), (A, 3)])?;
    for (offset, wanted) in values.into_iter().filter(|(offset, _)| *offset != A) {
        port.reads(offset, wanted, "each register for itself")?;
    }
    port.reads(LOCK, 1, "each register for itself")?;
    port.reads(A, 3, "each register for itself")?;
    port.reads(Q, 0xFEDC_BA98, "the word of the address")
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    for (offset, width, failure) in [
        (OE, B, Failure::AccessFault),
        (OE, H, Failure::AccessFault),
        (OE, AccessWidth::D, Failure::AccessFault),
        (OE + 2, W, Failure::Misaligned),
        (OE + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 1));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.reads(OE, 0, "nothing was written")
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    for (round, offset) in [0x38, 0x3C, 0x40, 0x100, 0xFFC].into_iter().enumerate() {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "there is no register")?;
        let count = port.off_map();
        held(count == 2 * round as u64 + 2, || format!("{count} noted"))?;
    }
    Ok(())
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.writes(RSCTRL, ALL)?;
    port.reads(RSCTRL, 0x3F, "the fields alone")
}

/// The choice: 32 bits, but the lock has one, and the clock is bit 0.
fn fields(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    for offset in [CK, OE, SEL, WE, MR, MRR, MPP, VRREN, VPPEN, A, D] {
        port.writes(offset, 0x89AB_CDEF)?;
        port.reads(offset, 0x89AB_CDEF, "32 bits")?;
    }
    for (data, wanted) in [(ALL, 1), (2, 0), (3, 1)] {
        port.writes(LOCK, data)?;
        port.reads(LOCK, wanted, "one bit")?;
    }
    let mut port = Port::ready(wrong)?;
    port.sets(&[(D, 1), (CK, 2)])?;
    port.advance(ENOUGH, HZ);
    port.writes(CK, 0)?;
    port.has(0, 0, "bit 1 is not the clock")?;
    port.writes(CK, 3)?;
    port.advance(ENOUGH, HZ);
    port.writes(CK, 2)?;
    port.has(0, 1, "bit 0 goes low beside bit 1")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    for round in 0..2 {
        for (offset, wanted) in [(LOCK, 0), (VRREN, 1), (RSCTRL, 1)] {
            port.reads(offset, wanted, &format!("reset {round}"))?;
        }
        port.shows(0, W, 0x6745_2301, "it can be read at once")?;
        port.advance(1000, HZ);
        port.sets(&[(LOCK, 1), (VRREN, 0), (RSCTRL, 0x3F)])?;
        port.reset();
    }
    Ok(())
}

/// The choice: 0.
fn reset_kept(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    let rest = [CK, OE, SEL, WE, MR, MRR, MPP, VPPEN, A, D];
    port.sets(&rest.map(|offset| (offset, 7)))?;
    port.reset();
    rest.into_iter()
        .try_for_each(|offset| port.reads(offset, 0, "after a reset"))
}

fn memory_kept(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong)?;
    port.pulse(2, 0x10, ENOUGH)?;
    port.reset();
    port.shows(8, W, 0x10, "after a reset")
}

fn empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    (0..0x800).try_for_each(|word| port.shows(4 * word, W, 0, "nobody has programmed it"))
}

fn window(wrong: Option<Wrong>) -> Result<(), String> {
    let content: Vec<u8> = (0..0x2000_u32)
        .map(|at| (at * 7 + at / 256) as u8)
        .collect();
    let mut port = Port::new(&content, wrong);
    for offset in (0..0x2000).step_by(4) {
        let byte = |at: u64| u64::from(content[(offset + at) as usize]);
        port.shows(offset + 3, B, byte(3), "a byte")?;
        port.shows(offset + 2, H, byte(2) + 256 * byte(3), "two bytes")?;
        let word = (0..4).rev().fold(0, |all, at| 256 * all + byte(at));
        port.shows(offset, W, word, "four bytes")?;
    }
    Ok(())
}

/// The choice: up to 32 bits, and aligned.
fn window_width(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    for (offset, width, wanted) in [
        (1, B, Ok(0x23)),
        (2, H, Ok(0x6745)),
        (4, W, Ok(0xEFCD_AB89)),
        (8, AccessWidth::D, Err(Failure::AccessFault)),
        (1, H, Err(Failure::Misaligned)),
        (2, W, Err(Failure::Misaligned)),
    ] {
        let answer = port.read(offset, width);
        held(answer == wanted, || {
            format!("{width:?} at {offset:#x}: {answer:x?}")
        })?;
    }
    Ok(())
}

fn lock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    port.writes(LOCK, 1)?;
    port.shows(0, W, 0, "the lock is taken")?;
    // Such a read begins nothing, so the lock could be taken again.
    port.sets(&[(LOCK, 0), (LOCK, 1)])?;
    port.reads(LOCK, 1, "no read is in progress")?;
    port.writes(LOCK, 0)?;
    port.shows(0, W, 0x6745_2301, "the lock is free")
}

fn lock_take(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    port.writes(LOCK, 1)?;
    port.reads(LOCK, 1, "no read is in progress")?;
    port.writes(LOCK, 0)?;
    port.shows(0, B, 1, "a read of 6 cycles")?;
    for _ in 0..6 {
        port.writes(LOCK, 1)?;
        port.reads(LOCK, 0, "it is in progress")?;
        port.advance(1, HZ);
    }
    port.writes(LOCK, 1)?;
    port.reads(LOCK, 1, "it is over")
}

fn lock_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    port.sets(&[(LOCK, 1), (LOCK, 0)])?;
    port.reads(LOCK, 0, "given back")
}

/// The choice: the registers can be written, and no bit is programmed.
fn unlocked(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong)?;
    port.writes(LOCK, 0)?;
    port.pulse(0, 1, ENOUGH)?;
    port.reads(D, 1, "it is written")?;
    port.has(0, 0, "no bit without the lock")
}

fn rsctrl(wrong: Option<Wrong>) -> Result<(), String> {
    for rsctrl in 0..64_u32 {
        let mut port = Port::new(&CONTENT, wrong);
        port.writes(RSCTRL, rsctrl)?;
        let unit = 1 << (rsctrl % 8);
        let long = |bit: u32| {
            if rsctrl >> bit & 1 != 0 {
                3 * unit
            } else {
                unit
            }
        };
        let (cycles, wanted) = (port.cycles(), long(3) + long(4) + long(5));
        held(cycles == wanted, || {
            format!("{rsctrl:#x}: {cycles} cycles, not {wanted}")
        })?;
        port.shows(0, B, 1, "a read")?;
        port.advance(wanted - 1, HZ);
        port.writes(LOCK, 1)?;
        port.reads(LOCK, 0, "a cycle before the end")?;
        port.advance(1, HZ);
        port.writes(LOCK, 1)?;
        port.reads(LOCK, 1, "the end")?;
    }
    Ok(())
}

/// The choice: 32 bits, and the address is the number of the word.
fn word(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong)?;
    port.pulse(5, 1 << 31, ENOUGH)?;
    port.pulse(0x7FF, 1, ENOUGH)?;
    port.has(5 + 0x800, 1 << 31, "11 bits count")?;
    port.writes(LOCK, 0)?;
    port.shows(0x14, W, 1 << 31, "word 5")?;
    port.shows(0x1FFC, W, 1, "the last word")
}

/// The choice: always.
fn q(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    for (place, wanted) in [(0, 0x6745_2301), (1, 0xEFCD_AB89), (2, 0x7654_3210), (4, 0)] {
        port.has(place, wanted, "without any signal")?;
    }
    Ok(())
}

/// The choice: ignored, and counted.
fn q_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    port.writes(Q, ALL)?;
    port.reads(Q, 0x6745_2301, "the memory")?;
    held(port.off_map() == 1, || "not noted".into())
}

/// The choice: nothing.
fn signals(wrong: Option<Wrong>) -> Result<(), String> {
    for level in [0, ALL] {
        let mut port = Port::ready(wrong)?;
        port.sets(&[OE, SEL, WE, MR, VRREN].map(|signal| (signal, level)))?;
        port.pulse(0, 1, ENOUGH)?;
        port.has(0, 1, "a bit is programmed")?;
        port.writes(LOCK, 0)?;
        port.shows(0, W, 1, "it can be read")?;
    }
    Ok(())
}

fn program(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong)?;
    port.sets(&[(A, 9), (D, 0x0800_0000), (CK, 1)])?;
    port.advance(ENOUGH, HZ);
    port.reads(Q, 0, "before the clock goes low")?;
    port.writes(CK, 0)?;
    port.reads(Q, 0x0800_0000, "programmed")?;
    port.has(8, 0, "the word before")?;
    port.has(10, 0, "the word after")
}

/// The choice: nothing.
fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong)?;
    for bits in [0, 3, 0x8000_0001, ALL] {
        port.pulse(0, bits, ENOUGH)?;
        port.reads(Q, 0, &format!("{bits:#x}"))?;
    }
    Ok(())
}

fn only_ones(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[0xF0], wrong);
    port.sets(&[(LOCK, 1), (MRR, 4)])?;
    port.advance(WAIT, HZ);
    for (bits, wanted) in [(1, 0xF1), (1, 0xF1), (0x10, 0xF1), (2, 0xF3)] {
        port.pulse(0, bits, ENOUGH)?;
        port.reads(Q, wanted, "one bit more at most")?;
    }
    Ok(())
}

/// The choice: nothing.
fn pulse_short(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong)?;
    port.pulse(0, 1, ENOUGH - 1)?;
    port.reads(Q, 0, "a cycle less than 50 us")?;
    port.pulse(0, 1, ENOUGH)?;
    port.reads(Q, 1, "50 us")?;
    port.pulse(0, 2, 8 * ENOUGH)?;
    port.reads(Q, 3, "400 us")
}

/// The choice: nothing.
fn voltages(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, data) in [(MRR, 9), (MRR, 0), (MPP, 1), (VPPEN, 1)] {
        let mut port = Port::ready(wrong)?;
        port.writes(offset, data)?;
        port.advance(WAIT, HZ);
        port.pulse(0, 1, ENOUGH)?;
        port.reads(Q, 0, &format!("{data} at {offset:#x}"))?;
    }
    for (wait, wanted) in [(WAIT - 1, 0), (WAIT, 1)] {
        let mut port = Port::ready(wrong)?;
        port.sets(&[(MPP, 1), (MPP, 0)])?;
        port.advance(wait, HZ);
        // The same value again changes nothing.
        port.sets(&[(MRR, 4), (MPP, 0), (VPPEN, 0)])?;
        port.pulse(0, 1, ENOUGH)?;
        port.reads(Q, wanted, &format!("after {wait} cycles"))?;
    }
    Ok(())
}

/// The choice: nothing.
fn unsteady(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, data) in [(A, 1), (D, 2), (LOCK, 0), (OE, 1), (MPP, 1)] {
        let mut port = Port::ready(wrong)?;
        port.sets(&[(D, 1), (CK, 1)])?;
        port.advance(ENOUGH, HZ);
        port.sets(&[(offset, data), (CK, 0)])?;
        port.has(1, 0, "the new place")?;
        port.has(0, 0, &format!("{data} was written to {offset:#x}"))?;
    }
    let mut port = Port::ready(wrong)?;
    port.sets(&[(D, 1), (CK, 1), (D, 1)])?;
    port.advance(ENOUGH, HZ);
    port.writes(CK, 0)?;
    port.reads(Q, 1, "the same value is no change")
}

/// The choice: nothing is programmed, and reads are right.
fn clock_range(wrong: Option<Wrong>) -> Result<(), String> {
    for (hz, wanted) in [
        (999_999, 0),
        (1_000_000, 1),
        (37_000_000, 1),
        (37_000_001, 0),
    ] {
        let mut port = Port::ready(wrong)?;
        port.sets(&[(D, 1), (CK, 1)])?;
        port.advance(hz / 20_000 + 1, hz);
        port.sets(&[(CK, 0), (LOCK, 0)])?;
        port.shows(0, W, wanted, &format!("a clock of {hz} Hz"))?;
    }
    Ok(())
}

/// The choice: none.
fn margin(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&CONTENT, wrong);
    port.writes(A, 1)?;
    for otp_mrr in [0, 4, 9, 15] {
        port.writes(MRR, otp_mrr)?;
        port.reads(Q, 0xEFCD_AB89, &format!("otp_mrr is {otp_mrr}"))?;
    }
    Ok(())
}

#[test]
fn the_registry_realizes_every_declared_check() {
    let contract = include_str!("../../../../profiles/sifive-otp-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    assert_eq!(CHECKS.len(), 56);
}

#[test]
fn every_check_keeps_the_model_and_refuses_its_wrong_block() {
    run(CHECKS);
}
