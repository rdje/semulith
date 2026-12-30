//! The port's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the ports that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use Drive::{High, Low, Nothing, PullsDown, PullsUp};

mod wrong;
use wrong::{Port, Wrong};

/// Settings of `PIN_CNF`.
const OUTPUT: u32 = 1;
const DISCONNECTED: u32 = 1 << 1;
const DOWN: u32 = 1 << 2;
const UP: u32 = 3 << 2;
const WAITS_HIGH: u32 = 2 << 16;
const WAITS_LOW: u32 = 3 << 16;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PIN-MAP-POS",
        obligation: "OB-PIN-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PIN-MAP-NEG",
        obligation: "OB-PIN-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PIN-ACCESS-OTHER-POS",
        obligation: "OB-PIN-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PIN-ACCESS-OTHER-NEG",
        obligation: "OB-PIN-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PIN-RESERVED-POS",
        obligation: "OB-PIN-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PIN-RESERVED-NEG",
        obligation: "OB-PIN-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PIN-RESERVED-BITS-POS",
        obligation: "OB-PIN-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PIN-RESERVED-BITS-NEG",
        obligation: "OB-PIN-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PIN-READ-ONLY-POS",
        obligation: "OB-PIN-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-PIN-READ-ONLY-NEG",
        obligation: "OB-PIN-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-PIN-PINS-ABSENT-POS",
        obligation: "OB-PIN-PINS-ABSENT",
        evidence: Evidence::Keeps(pins_absent),
    },
    ContractCheck {
        id: "CHK-PIN-PINS-ABSENT-NEG",
        obligation: "OB-PIN-PINS-ABSENT",
        evidence: Evidence::Refuses(pins_absent, Wrong::AllPinsAreThere),
    },
    ContractCheck {
        id: "CHK-PIN-LEVEL-POS",
        obligation: "OB-PIN-LEVEL",
        evidence: Evidence::Keeps(level),
    },
    ContractCheck {
        id: "CHK-PIN-LEVEL-NEG",
        obligation: "OB-PIN-LEVEL",
        evidence: Evidence::Refuses(level, Wrong::InputsDrive),
    },
    ContractCheck {
        id: "CHK-PIN-SINGLE-POS",
        obligation: "OB-PIN-SINGLE",
        evidence: Evidence::Keeps(single),
    },
    ContractCheck {
        id: "CHK-PIN-SINGLE-NEG",
        obligation: "OB-PIN-SINGLE",
        evidence: Evidence::Refuses(single, Wrong::SetWritesAll),
    },
    ContractCheck {
        id: "CHK-PIN-DIRECTION-POS",
        obligation: "OB-PIN-DIRECTION",
        evidence: Evidence::Keeps(direction),
    },
    ContractCheck {
        id: "CHK-PIN-DIRECTION-NEG",
        obligation: "OB-PIN-DIRECTION",
        evidence: Evidence::Refuses(direction, Wrong::TwoDirections),
    },
    ContractCheck {
        id: "CHK-PIN-DRIVE-POS",
        obligation: "OB-PIN-DRIVE",
        evidence: Evidence::Keeps(drive),
    },
    ContractCheck {
        id: "CHK-PIN-DRIVE-NEG",
        obligation: "OB-PIN-DRIVE",
        evidence: Evidence::Refuses(drive, Wrong::DrivesBoth),
    },
    ContractCheck {
        id: "CHK-PIN-PULL-POS",
        obligation: "OB-PIN-PULL",
        evidence: Evidence::Keeps(pull),
    },
    ContractCheck {
        id: "CHK-PIN-PULL-NEG",
        obligation: "OB-PIN-PULL",
        evidence: Evidence::Refuses(pull, Wrong::PullsAreExchanged),
    },
    ContractCheck {
        id: "CHK-PIN-IN-POS",
        obligation: "OB-PIN-IN",
        evidence: Evidence::Keeps(input),
    },
    ContractCheck {
        id: "CHK-PIN-IN-NEG",
        obligation: "OB-PIN-IN",
        evidence: Evidence::Refuses(input, Wrong::OutputsReadZero),
    },
    ContractCheck {
        id: "CHK-PIN-IN-DISCONNECTED-POS",
        obligation: "OB-PIN-IN-DISCONNECTED",
        evidence: Evidence::Keeps(in_disconnected),
    },
    ContractCheck {
        id: "CHK-PIN-IN-DISCONNECTED-NEG",
        obligation: "OB-PIN-IN-DISCONNECTED",
        evidence: Evidence::Refuses(in_disconnected, Wrong::ReadsThroughNoBuffer),
    },
    ContractCheck {
        id: "CHK-PIN-SENSE-POS",
        obligation: "OB-PIN-SENSE",
        evidence: Evidence::Keeps(sense),
    },
    ContractCheck {
        id: "CHK-PIN-SENSE-NEG",
        obligation: "OB-PIN-SENSE",
        evidence: Evidence::Refuses(sense, Wrong::SensesTheOther),
    },
    ContractCheck {
        id: "CHK-PIN-SENSE-BUFFER-POS",
        obligation: "OB-PIN-SENSE-BUFFER",
        evidence: Evidence::Keeps(sense_buffer),
    },
    ContractCheck {
        id: "CHK-PIN-SENSE-BUFFER-NEG",
        obligation: "OB-PIN-SENSE-BUFFER",
        evidence: Evidence::Refuses(sense_buffer, Wrong::SensesThroughNoBuffer),
    },
    ContractCheck {
        id: "CHK-PIN-VALUES-OTHER-POS",
        obligation: "OB-PIN-VALUES-OTHER",
        evidence: Evidence::Keeps(values_other),
    },
    ContractCheck {
        id: "CHK-PIN-VALUES-OTHER-NEG",
        obligation: "OB-PIN-VALUES-OTHER",
        evidence: Evidence::Refuses(values_other, Wrong::OtherValuesDoMore),
    },
    ContractCheck {
        id: "CHK-PIN-DETECT-POS",
        obligation: "OB-PIN-DETECT",
        evidence: Evidence::Keeps(detect),
    },
    ContractCheck {
        id: "CHK-PIN-DETECT-NEG",
        obligation: "OB-PIN-DETECT",
        evidence: Evidence::Refuses(detect, Wrong::OnlyPinZeroDetects),
    },
    ContractCheck {
        id: "CHK-PIN-DETECT-ENABLED-POS",
        obligation: "OB-PIN-DETECT-ENABLED",
        evidence: Evidence::Keeps(detect_enabled),
    },
    ContractCheck {
        id: "CHK-PIN-DETECT-ENABLED-NEG",
        obligation: "OB-PIN-DETECT-ENABLED",
        evidence: Evidence::Refuses(detect_enabled, Wrong::WaitsForAChange),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-POS",
        obligation: "OB-PIN-LATCH",
        evidence: Evidence::Keeps(latch),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-NEG",
        obligation: "OB-PIN-LATCH",
        evidence: Evidence::Refuses(latch, Wrong::LatchForgets),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-CLEAR-POS",
        obligation: "OB-PIN-LATCH-CLEAR",
        evidence: Evidence::Keeps(latch_clear),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-CLEAR-NEG",
        obligation: "OB-PIN-LATCH-CLEAR",
        evidence: Evidence::Refuses(latch_clear, Wrong::ClearsWhatIsThere),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-MODE-POS",
        obligation: "OB-PIN-LATCH-MODE",
        evidence: Evidence::Keeps(latch_mode),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-MODE-NEG",
        obligation: "OB-PIN-LATCH-MODE",
        evidence: Evidence::Refuses(latch_mode, Wrong::NeverLatched),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-EDGE-POS",
        obligation: "OB-PIN-LATCH-EDGE",
        evidence: Evidence::Keeps(latch_edge),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-EDGE-NEG",
        obligation: "OB-PIN-LATCH-EDGE",
        evidence: Evidence::Refuses(latch_edge, Wrong::NoNewEdge),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-ZERO-POS",
        obligation: "OB-PIN-LATCH-ZERO",
        evidence: Evidence::Keeps(latch_zero),
    },
    ContractCheck {
        id: "CHK-PIN-LATCH-ZERO-NEG",
        obligation: "OB-PIN-LATCH-ZERO",
        evidence: Evidence::Refuses(latch_zero, Wrong::ZeroMakesAnEdge),
    },
    ContractCheck {
        id: "CHK-PIN-OTHERS-POS",
        obligation: "OB-PIN-OTHERS",
        evidence: Evidence::Keeps(others),
    },
    ContractCheck {
        id: "CHK-PIN-OTHERS-NEG",
        obligation: "OB-PIN-OTHERS",
        evidence: Evidence::Refuses(others, Wrong::KeepsWhatWasTaken),
    },
    ContractCheck {
        id: "CHK-PIN-RESET-POS",
        obligation: "OB-PIN-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PIN-RESET-NEG",
        obligation: "OB-PIN-RESET",
        evidence: Evidence::Refuses(reset, Wrong::BuffersStartConnected),
    },
];

/// The register of one pin.
fn cnf(pin: u32) -> u64 {
    PIN_CNF + u64::from(4 * pin)
}

impl Port {
    /// Hold what a pin does to its wire to one answer.
    fn drives(&mut self, pin: u32, wanted: Drive, why: &str) -> Result<(), String> {
        let found = self.block.drive(pin);
        held(found == wanted, || {
            format!("{why}: pin {pin} is {found:?}, not {wanted:?}")
        })
    }

    /// Hold DETECT to one answer, and whether it has risen since the last question.
    fn signals(&mut self, detects: bool, has_risen: bool, why: &str) -> Result<(), String> {
        let found = (self.block.detects(), self.block.take_edge());
        held(found == (detects, has_risen), || {
            format!("{why}: {found:?}")
        })
    }
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_no_reserved_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(OUT, 0x0123_4567)?;
    port.writes(DIR, 0x89AB_CDEF)?;
    port.writes(DETECTMODE, 1)?;
    for pin in 0..32 {
        port.writes(cnf(pin), pin << 8 & 0x700 | pin & 1 | 2)?;
    }
    port.reads(OUT, 0x0123_4567, "the levels")?;
    port.reads(
        DIR,
        0xAAAA_AAAA,
        "the directions, from the registers of the pins",
    )?;
    port.reads(DETECTMODE, 1, "the source")?;
    for pin in 0..32 {
        port.reads(
            cnf(pin),
            pin << 8 & 0x700 | pin & 1 | 2,
            "a register of its own",
        )?;
    }
    Ok(())
}

/// The choice: such a pin has no bits, and its register reads 0.
fn pins_absent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::of(10, wrong);
    port.block.see(u32::MAX);
    for pin in 0..32 {
        port.writes(cnf(pin), WAITS_HIGH | OUTPUT)?;
        port.reads(
            cnf(pin),
            if pin < 10 { WAITS_HIGH | OUTPUT } else { 0 },
            "a pin",
        )?;
    }
    port.reads(DIR, 0x3FF, "ten pins")?;
    for (offset, reads) in [(OUTSET, OUT), (OUT, OUT), (DIRSET, DIR), (DIR, DIR)] {
        port.writes(offset, u32::MAX)?;
        port.reads(reads, 0x3FF, "ten pins")?;
    }
    for offset in [IN, LATCH] {
        port.reads(offset, 0x3FF, "ten pins")?;
    }
    Ok(())
}

fn level(wrong: Option<Wrong>) -> Result<(), String> {
    for pin in 0..32 {
        let mut port = Port::started(wrong);
        for (out, wanted) in [(1 << pin, High), (!(1 << pin), Low)] {
            port.writes(OUT, out)?;
            port.writes(DIR, 1 << pin)?;
            port.drives(pin, wanted, "an output")?;
            for other in (0..32).filter(|other| *other != pin) {
                port.drives(other, Nothing, "an input")?;
            }
        }
    }
    Ok(())
}

fn single(wrong: Option<Wrong>) -> Result<(), String> {
    for (register, set, clear) in [(OUT, OUTSET, OUTCLR), (DIR, DIRSET, DIRCLR)] {
        let mut port = Port::started(wrong);
        port.writes(set, 0x8000_0011)?;
        port.writes(set, 0x0000_0102)?;
        port.writes(clear, 0x8000_0001)?;
        port.writes(clear, 0)?;
        for offset in [register, set, clear] {
            port.reads(offset, 0x0000_0112, "single bits")?;
        }
        for offset in if register == OUT {
            [DIR, DIRSET, DIRCLR]
        } else {
            [OUT, OUTSET, OUTCLR]
        } {
            port.reads(offset, 0, "the other register")?;
        }
    }
    Ok(())
}

fn direction(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for pin in 0..32 {
        port.writes(DIRSET, 1 << pin)?;
        port.reads(cnf(pin), DISCONNECTED | OUTPUT, "from DIR")?;
        port.writes(cnf(pin), DISCONNECTED)?;
        port.reads(DIR, 0, "from the pin, an input")?;
        port.writes(cnf(pin), OUTPUT)?;
        port.reads(DIR, 1 << pin, "from the pin, an output")?;
        port.writes(DIRCLR, 1 << pin)?;
        port.reads(cnf(pin), 0, "from DIR again")?;
    }
    Ok(())
}

fn drive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (drive, low, high) in [
        (0, Low, High),
        (1, Low, High),
        (2, Low, High),
        (3, Low, High),
        (4, Nothing, High),
        (5, Nothing, High),
        (6, Low, Nothing),
        (7, Low, Nothing),
    ] {
        port.writes(cnf(7), drive << 8 | OUTPUT)?;
        for (out, wanted) in [(0, low), (1 << 7, high)] {
            port.writes(OUT, out)?;
            port.drives(7, wanted, "a strength")?;
        }
    }
    Ok(())
}

fn pull(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (setting, wanted) in [(0, Nothing), (DOWN, PullsDown), (UP, PullsUp)] {
        port.writes(cnf(9), setting)?;
        port.drives(9, wanted, "an input")?;
        port.writes(cnf(9), setting | OUTPUT)?;
        port.drives(9, Low, "an output drives its level")?;
        // An open drain that lets go of a 1.
        port.writes(OUTSET, 1 << 9)?;
        port.writes(cnf(9), setting | OUTPUT | 6 << 8)?;
        port.drives(9, wanted, "it lets go")?;
        port.writes(OUTCLR, 1 << 9)?;
    }
    Ok(())
}

fn input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for pin in 0..32 {
        port.writes(cnf(pin), pin & OUTPUT)?;
    }
    for levels in [0x0F0F_3355, 0xF0F0_CCAA, 0, u32::MAX] {
        port.block.see(levels);
        port.reads(IN, levels, "the levels")?;
    }
    Ok(())
}

/// The choice: 0.
fn in_disconnected(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.see(u32::MAX);
    port.reads(IN, 0, "no buffer is connected")?;
    port.writes(cnf(3), 0)?;
    port.reads(IN, 1 << 3, "one is")?;
    port.writes(cnf(3), DISCONNECTED)?;
    port.reads(IN, 0, "not any more")
}

fn sense(wrong: Option<Wrong>) -> Result<(), String> {
    for pin in 0..32 {
        for (setting, levels) in [
            (WAITS_HIGH, [0, 1 << pin]),
            (WAITS_LOW, [u32::MAX, !(1 << pin)]),
        ] {
            let mut port = Port::started(wrong);
            port.block.see(levels[0]);
            port.writes(cnf(pin), setting)?;
            port.reads(LATCH, 0, "not the level")?;
            port.block.see(levels[1]);
            port.reads(LATCH, 1 << pin, "the level")?;
        }
    }
    Ok(())
}

fn sense_buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (setting, levels) in [(WAITS_HIGH, u32::MAX), (WAITS_LOW, 0)] {
        port.block.see(levels);
        port.writes(cnf(4), setting | DISCONNECTED)?;
        port.reads(LATCH, 0, "the buffer is disconnected")?;
        port.signals(false, false, "no signal")?;
    }
    Ok(())
}

/// The choice: no pull, and no wait.
fn values_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(cnf(6), 1 << 16 | 2 << 2)?;
    port.reads(cnf(6), 1 << 16 | 2 << 2, "the values are kept")?;
    port.drives(6, Nothing, "no pull")?;
    for levels in [0, u32::MAX] {
        port.block.see(levels);
        port.reads(LATCH, 0, "no wait")?;
    }
    Ok(())
}

fn detect(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.signals(false, false, "no pin waits")?;
    port.writes(cnf(0), WAITS_HIGH)?;
    port.writes(cnf(31), WAITS_HIGH)?;
    for (levels, detects, has_risen) in [
        (1 << 31, true, true),
        (1 << 31 | 1, true, false),
        (1, true, false),
        (0, false, false),
        (1, true, true),
    ] {
        port.block.see(levels);
        port.signals(detects, has_risen, "one signal of all pins")?;
    }
    Ok(())
}

fn detect_enabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.see(1 << 12);
    port.writes(cnf(12), WAITS_HIGH)?;
    port.signals(true, true, "the level was there")?;
    port.reads(LATCH, 1 << 12, "it has seen it")
}

/// Both pins wait for a high level, and pin 1 has seen it.
fn latched(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    port.writes(cnf(0), WAITS_HIGH)?;
    port.writes(cnf(1), WAITS_HIGH)?;
    port.block.see(0b10);
    Ok(port)
}

fn latch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = latched(wrong)?;
    port.reads(LATCH, 0b10, "pin 1")?;
    port.block.see(0);
    port.reads(LATCH, 0b10, "the level has gone")?;
    port.block.see(0b01);
    port.reads(LATCH, 0b11, "both have seen it")
}

fn latch_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = latched(wrong)?;
    port.block.see(0b01);
    port.writes(LATCH, 0)?;
    port.reads(LATCH, 0b11, "a 0 leaves them")?;
    port.writes(LATCH, 0b11)?;
    port.reads(LATCH, 0b01, "pin 0 still has its level")?;
    port.block.see(0);
    port.writes(LATCH, 0b10)?;
    port.reads(LATCH, 0b01, "the bit of another pin")?;
    port.writes(LATCH, 0b01)?;
    port.reads(LATCH, 0, "cleared")
}

fn latch_mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = latched(wrong)?;
    port.block.see(0);
    port.signals(false, true, "from the pins")?;
    port.writes(DETECTMODE, 1)?;
    port.signals(true, true, "from LATCH")?;
    port.writes(LATCH, 0b10)?;
    port.signals(false, false, "all bits are clear")?;
    port.block.see(0b01);
    port.block.see(0);
    port.signals(true, true, "it stays with the bit")?;
    port.writes(DETECTMODE, 0)?;
    port.signals(false, false, "from the pins again")
}

fn latch_edge(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = latched(wrong)?;
    port.writes(DETECTMODE, 1)?;
    port.block.see(0b11);
    port.signals(true, true, "both")?;
    port.block.see(0b01);
    port.writes(LATCH, 0b10)?;
    port.signals(true, true, "one is left")?;
    port.writes(LATCH, 0b01)?;
    port.signals(true, true, "it cannot be cleared")?;
    port.block.see(0);
    port.writes(LATCH, 0b01)?;
    port.signals(false, false, "none is left")?;
    port.writes(DETECTMODE, 0)?;
    port.block.see(0b11);
    port.signals(true, true, "the level")?;
    port.writes(LATCH, 0b01)?;
    port.signals(true, false, "without the mode there is no new edge")
}

/// The choice: such a write does nothing.
fn latch_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = latched(wrong)?;
    port.writes(DETECTMODE, 1)?;
    port.signals(true, true, "a bit is set")?;
    port.writes(LATCH, 0)?;
    port.signals(true, false, "no new edge")
}

fn others(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let taken = |is_output, level, is_connected| Taken {
        is_output,
        level,
        is_connected,
    };
    port.block.see(1 << 8);
    port.block.take(8, taken(Some(true), Some(true), false));
    port.drives(8, High, "another device drives it")?;
    port.writes(cnf(8), OUTPUT | DISCONNECTED)?;
    port.drives(8, High, "a write does not count")?;
    port.block.take(8, taken(None, Some(true), false));
    port.drives(8, High, "the level alone")?;
    port.block.take(8, taken(Some(false), None, true));
    port.drives(8, Nothing, "an input of another device")?;
    port.reads(IN, 1 << 8, "with its buffer")?;
    port.reads(cnf(8), OUTPUT | DISCONNECTED, "the register is what it was")?;
    port.block.take(8, Taken::default());
    port.drives(8, Low, "the registers count again")?;
    port.reads(IN, 0, "and the buffer is disconnected")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.see(u32::MAX);
    for offset in [
        OUT, OUTSET, OUTCLR, IN, DIR, DIRSET, DIRCLR, LATCH, DETECTMODE,
    ] {
        port.reads(offset, 0, "after a reset")?;
    }
    for pin in 0..32 {
        port.reads(cnf(pin), DISCONNECTED, "after a reset")?;
        port.drives(pin, Nothing, "after a reset")?;
    }
    port.signals(false, false, "after a reset")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-gpio-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
