//! The pads' contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the pads that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PADS2-MAP-POS",
        obligation: "OB-PADS2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PADS2-MAP-NEG",
        obligation: "OB-PADS2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PADS2-ALIAS-POS",
        obligation: "OB-PADS2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-PADS2-ALIAS-NEG",
        obligation: "OB-PADS2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-PADS2-ALIAS-READ-POS",
        obligation: "OB-PADS2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-PADS2-ALIAS-READ-NEG",
        obligation: "OB-PADS2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-PADS2-NARROW-WRITE-POS",
        obligation: "OB-PADS2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-PADS2-NARROW-WRITE-NEG",
        obligation: "OB-PADS2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-PADS2-NARROW-READ-POS",
        obligation: "OB-PADS2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-PADS2-NARROW-READ-NEG",
        obligation: "OB-PADS2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-PADS2-ACCESS-OTHER-POS",
        obligation: "OB-PADS2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-PADS2-ACCESS-OTHER-NEG",
        obligation: "OB-PADS2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-PADS2-RESERVED-POS",
        obligation: "OB-PADS2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-PADS2-RESERVED-NEG",
        obligation: "OB-PADS2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-PADS2-RESERVED-BITS-POS",
        obligation: "OB-PADS2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-PADS2-RESERVED-BITS-NEG",
        obligation: "OB-PADS2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-PADS2-OUTPUT-DISABLE-POS",
        obligation: "OB-PADS2-OUTPUT-DISABLE",
        evidence: Evidence::Keeps(output_disable),
    },
    ContractCheck {
        id: "CHK-PADS2-OUTPUT-DISABLE-NEG",
        obligation: "OB-PADS2-OUTPUT-DISABLE",
        evidence: Evidence::Refuses(output_disable, Wrong::OdIgnored),
    },
    ContractCheck {
        id: "CHK-PADS2-INPUT-POS",
        obligation: "OB-PADS2-INPUT",
        evidence: Evidence::Keeps(input),
    },
    ContractCheck {
        id: "CHK-PADS2-INPUT-NEG",
        obligation: "OB-PADS2-INPUT",
        evidence: Evidence::Refuses(input, Wrong::SeesWhatItDrives),
    },
    ContractCheck {
        id: "CHK-PADS2-INPUT-OFF-POS",
        obligation: "OB-PADS2-INPUT-OFF",
        evidence: Evidence::Keeps(input_off),
    },
    ContractCheck {
        id: "CHK-PADS2-INPUT-OFF-NEG",
        obligation: "OB-PADS2-INPUT-OFF",
        evidence: Evidence::Refuses(input_off, Wrong::OffIsHigh),
    },
    ContractCheck {
        id: "CHK-PADS2-DRIVEN-POS",
        obligation: "OB-PADS2-DRIVEN",
        evidence: Evidence::Keeps(driven),
    },
    ContractCheck {
        id: "CHK-PADS2-DRIVEN-NEG",
        obligation: "OB-PADS2-DRIVEN",
        evidence: Evidence::Refuses(driven, Wrong::PullsWin),
    },
    ContractCheck {
        id: "CHK-PADS2-OUTSIDE-POS",
        obligation: "OB-PADS2-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-PADS2-OUTSIDE-NEG",
        obligation: "OB-PADS2-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::ResistorIgnored),
    },
    ContractCheck {
        id: "CHK-PADS2-PULL-UP-POS",
        obligation: "OB-PADS2-PULL-UP",
        evidence: Evidence::Keeps(pull_up),
    },
    ContractCheck {
        id: "CHK-PADS2-PULL-UP-NEG",
        obligation: "OB-PADS2-PULL-UP",
        evidence: Evidence::Refuses(pull_up, Wrong::PullUpMissing),
    },
    ContractCheck {
        id: "CHK-PADS2-PULL-DOWN-POS",
        obligation: "OB-PADS2-PULL-DOWN",
        evidence: Evidence::Keeps(pull_down),
    },
    ContractCheck {
        id: "CHK-PADS2-PULL-DOWN-NEG",
        obligation: "OB-PADS2-PULL-DOWN",
        evidence: Evidence::Refuses(pull_down, Wrong::PullDownIsUp),
    },
    ContractCheck {
        id: "CHK-PADS2-KEEPER-POS",
        obligation: "OB-PADS2-KEEPER",
        evidence: Evidence::Keeps(keeper),
    },
    ContractCheck {
        id: "CHK-PADS2-KEEPER-NEG",
        obligation: "OB-PADS2-KEEPER",
        evidence: Evidence::Refuses(keeper, Wrong::KeeperPullsUp),
    },
    ContractCheck {
        id: "CHK-PADS2-FLOATING-POS",
        obligation: "OB-PADS2-FLOATING",
        evidence: Evidence::Keeps(floating),
    },
    ContractCheck {
        id: "CHK-PADS2-FLOATING-NEG",
        obligation: "OB-PADS2-FLOATING",
        evidence: Evidence::Refuses(floating, Wrong::FloatsHigh),
    },
    ContractCheck {
        id: "CHK-PADS2-CONFLICT-POS",
        obligation: "OB-PADS2-CONFLICT",
        evidence: Evidence::Keeps(conflict),
    },
    ContractCheck {
        id: "CHK-PADS2-CONFLICT-NEG",
        obligation: "OB-PADS2-CONFLICT",
        evidence: Evidence::Refuses(conflict, Wrong::ChipWins),
    },
    ContractCheck {
        id: "CHK-PADS2-STRENGTH-POS",
        obligation: "OB-PADS2-STRENGTH",
        evidence: Evidence::Keeps(strength),
    },
    ContractCheck {
        id: "CHK-PADS2-STRENGTH-NEG",
        obligation: "OB-PADS2-STRENGTH",
        evidence: Evidence::Refuses(strength, Wrong::StrengthIsLinear),
    },
    ContractCheck {
        id: "CHK-PADS2-SLEW-POS",
        obligation: "OB-PADS2-SLEW",
        evidence: Evidence::Keeps(slew),
    },
    ContractCheck {
        id: "CHK-PADS2-SLEW-NEG",
        obligation: "OB-PADS2-SLEW",
        evidence: Evidence::Refuses(slew, Wrong::FastIsSlow),
    },
    ContractCheck {
        id: "CHK-PADS2-SCHMITT-POS",
        obligation: "OB-PADS2-SCHMITT",
        evidence: Evidence::Keeps(schmitt),
    },
    ContractCheck {
        id: "CHK-PADS2-SCHMITT-NEG",
        obligation: "OB-PADS2-SCHMITT",
        evidence: Evidence::Refuses(schmitt, Wrong::HysteresisExchanged),
    },
    ContractCheck {
        id: "CHK-PADS2-VOLTAGE-POS",
        obligation: "OB-PADS2-VOLTAGE",
        evidence: Evidence::Keeps(voltage),
    },
    ContractCheck {
        id: "CHK-PADS2-VOLTAGE-NEG",
        obligation: "OB-PADS2-VOLTAGE",
        evidence: Evidence::Refuses(voltage, Wrong::VoltageExchanged),
    },
    ContractCheck {
        id: "CHK-PADS2-ISOLATED-POS",
        obligation: "OB-PADS2-ISOLATED",
        evidence: Evidence::Keeps(isolated),
    },
    ContractCheck {
        id: "CHK-PADS2-ISOLATED-NEG",
        obligation: "OB-PADS2-ISOLATED",
        evidence: Evidence::Refuses(isolated, Wrong::LatchIsOpen),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-CLEARED-POS",
        obligation: "OB-PADS2-ISO-CLEARED",
        evidence: Evidence::Keeps(iso_cleared),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-CLEARED-NEG",
        obligation: "OB-PADS2-ISO-CLEARED",
        evidence: Evidence::Refuses(iso_cleared, Wrong::LatchStaysShut),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-INPUT-POS",
        obligation: "OB-PADS2-ISO-INPUT",
        evidence: Evidence::Keeps(iso_input),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-INPUT-NEG",
        obligation: "OB-PADS2-ISO-INPUT",
        evidence: Evidence::Refuses(iso_input, Wrong::LatchStopsTheInput),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-START-POS",
        obligation: "OB-PADS2-ISO-START",
        evidence: Evidence::Keeps(iso_start),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-START-NEG",
        obligation: "OB-PADS2-ISO-START",
        evidence: Evidence::Refuses(iso_start, Wrong::LatchStartsOn),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-RESET-POS",
        obligation: "OB-PADS2-ISO-RESET",
        evidence: Evidence::Keeps(iso_reset),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-RESET-NEG",
        obligation: "OB-PADS2-ISO-RESET",
        evidence: Evidence::Refuses(iso_reset, Wrong::ResetIsolates),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-KEEPER-POS",
        obligation: "OB-PADS2-ISO-KEEPER",
        evidence: Evidence::Keeps(iso_keeper),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-KEEPER-NEG",
        obligation: "OB-PADS2-ISO-KEEPER",
        evidence: Evidence::Refuses(iso_keeper, Wrong::KeeperWorksOn),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-RACE-POS",
        obligation: "OB-PADS2-ISO-RACE",
        evidence: Evidence::Keeps(iso_race),
    },
    ContractCheck {
        id: "CHK-PADS2-ISO-RACE-NEG",
        obligation: "OB-PADS2-ISO-RACE",
        evidence: Evidence::Refuses(iso_race, Wrong::NewSettingsReachThePad),
    },
    ContractCheck {
        id: "CHK-PADS2-RESET-POS",
        obligation: "OB-PADS2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PADS2-RESET-NEG",
        obligation: "OB-PADS2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsWithoutPulls),
    },
];

/// A pad that is open and pulled down, one without a pull, and one that is pulled up, each with its input on.
const USUAL: u32 = FREE | PDE;
const FREE: u32 = IE | 1 << DRIVE | SCHMITT;
const UP: u32 = FREE | PUE;

/// The register of the pad `pad`.
const fn of(pad: usize) -> u64 {
    4 * (pad as u64 + 1)
}

const fn drives(level: bool) -> Drive {
    Drive {
        level,
        is_enabled: true,
    }
}

impl Port {
    fn control(&mut self, pad: usize, value: u32) -> Result<(), String> {
        self.writes(of(pad), value)
    }

    fn has(&self, pad: usize, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.level(pad);
        held(found == wanted, || {
            format!("{why}: the pad {pad} is {found}")
        })
    }

    fn sees(&self, pad: usize, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.input(pad);
        held(found == wanted, || {
            format!("{why}: the chip sees {found} at the pad {pad}")
        })
    }
}

fn alias(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).changes_single_bits()
}

/// The choice: an ordinary load.
fn alias_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_at_every_place()
}

fn narrow_write(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_a_narrow_store_whole()
}

fn narrow_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).gives_a_narrow_load_its_part()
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
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    for (pads, count) in [(Pads::user(), 50), (Pads::flash(), 6)] {
        let mut port = Port::of(pads, wrong);
        for pad in 0..count {
            port.control(pad, FREE)?;
        }
        for pad in 0..count {
            port.control(pad, UP)?;
            for other in 0..count {
                port.has(other, other == pad, "one is pulled up")?;
            }
            port.control(pad, FREE)?;
        }
    }
    Ok(())
}

fn output_disable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(5, USUAL)?;
    port.block.drive(5, drives(true));
    port.has(5, true, "the function drives it")?;
    port.control(5, USUAL | OD)?;
    port.has(5, false, "OD comes first")?;
    port.control(5, USUAL)?;
    port.has(5, true, "the function drives it again")
}

fn input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(9, USUAL)?;
    for level in [true, false, true] {
        port.block.connect(9, Outside::Driven(level));
        port.sees(9, level, "the level at the pad")?;
        port.block.drive(9, drives(false));
        port.sees(9, level, "not what the chip drives")?;
    }
    Ok(())
}

/// The choice: a low level.
fn input_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(9, UP & !IE)?;
    port.has(9, true, "it is pulled up")?;
    port.sees(9, false, "the input is off")
}

fn driven(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for control in [USUAL, UP, FREE, UP | PDE] {
        port.control(0, control)?;
        for level in [true, false] {
            port.block.drive(0, drives(level));
            port.has(0, level, "the chip drives it")?;
        }
        port.block.drive(0, Drive::default());
    }
    Ok(())
}

fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for control in [USUAL, UP, FREE, UP | PDE] {
        port.control(0, control)?;
        for level in [true, false] {
            port.block.connect(0, Outside::Driven(level));
            port.has(0, level, "an outside part drives it")?;
            port.block.connect(0, Outside::Pulled(!level));
            port.has(0, !level, "an outside resistor pulls it")?;
        }
    }
    Ok(())
}

fn pull_up(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(12, UP)?;
    port.has(12, true, "it is pulled up")?;
    port.block.connect(12, Outside::Driven(false));
    port.has(12, false, "a button to ground")?;
    port.block.connect(12, Outside::Open);
    port.has(12, true, "the button is open")
}

fn pull_down(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(12, USUAL)?;
    port.has(12, false, "it is pulled down")?;
    port.block.connect(12, Outside::Driven(true));
    port.has(12, true, "a button to the supply")?;
    port.block.connect(12, Outside::Open);
    port.has(12, false, "the button is open")
}

fn keeper(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(12, UP | PDE)?;
    for level in [false, true, false] {
        port.block.drive(12, drives(level));
        port.block.drive(12, Drive::default());
        port.has(12, level, "it keeps what the chip drove")?;
        port.block.connect(12, Outside::Driven(!level));
        port.block.connect(12, Outside::Open);
        port.has(12, !level, "it keeps what an outside part drove")?;
    }
    Ok(())
}

/// The choice: low, and the model tells it.
fn floating(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.connect(3, Outside::Driven(true));
    port.control(3, FREE)?;
    held(!port.block.is_floating(3), || {
        "a pad that is driven floats".to_owned()
    })?;
    port.block.connect(3, Outside::Open);
    port.has(3, false, "nothing drives it or pulls it")?;
    held(port.block.is_floating(3), || "it does not float".to_owned())
}

/// The choice: the outside part wins, and the model tells it.
fn conflict(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(3, USUAL)?;
    for (inside, outside) in [(false, false), (false, true), (true, false), (true, true)] {
        port.block.drive(3, drives(inside));
        port.block.connect(3, Outside::Driven(outside));
        port.has(3, outside, "both drive it")?;
        let is_told = port.block.is_fought_over(3);
        held(is_told == (inside != outside), || {
            format!("{inside} against {outside}: {is_told}")
        })?;
    }
    Ok(())
}

fn strength(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (code, wanted) in (0..).zip([2, 4, 8, 12]) {
        port.control(7, FREE & !(3 << DRIVE) | code << DRIVE)?;
        let found = port.block.strength(7);
        held(found == wanted, || {
            format!("the code {code} has {found} mA")
        })?;
    }
    Ok(())
}

fn slew(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (control, wanted) in [(USUAL, false), (USUAL | SLEWFAST, true)] {
        port.control(7, control)?;
        held(port.block.is_fast(7) == wanted, || {
            format!("{control:#x}: it is not")
        })?;
    }
    Ok(())
}

fn schmitt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (control, wanted) in [(USUAL, true), (USUAL & !SCHMITT, false)] {
        port.control(7, control)?;
        held(port.block.has_hysteresis(7) == wanted, || {
            format!("{control:#x}: it is not")
        })?;
    }
    Ok(())
}

fn voltage(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for value in [0, 1, 0] {
        port.writes(VOLTAGE_SELECT, value)?;
        let found = port.block.is_for_1v8();
        held(found == (value == 1), || {
            format!("{value} is for 1.8 V: {found}")
        })?;
    }
    Ok(())
}

fn isolated(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(20, USUAL)?;
    port.block.drive(20, drives(true));
    port.control(20, USUAL | ISO)?;
    port.block.drive(20, drives(false));
    port.has(20, true, "the function has changed")?;
    port.control(20, USUAL | ISO | OD)?;
    port.has(20, true, "the settings have changed")?;
    port.control(21, UP)?;
    port.control(21, UP | ISO)?;
    port.control(21, USUAL | ISO)?;
    port.has(21, true, "a pull-up is held")
}

fn iso_cleared(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.drive(20, drives(true));
    port.has(20, false, "the latch is shut after a power-up")?;
    port.control(20, USUAL)?;
    port.has(20, true, "it is open, and the function drives")?;
    port.control(21, UP)?;
    port.has(21, true, "it is open, and pulled up")
}

fn iso_input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(9, USUAL)?;
    port.control(9, USUAL | ISO)?;
    for level in [true, false, true] {
        port.block.connect(9, Outside::Driven(level));
        port.sees(9, level, "the level at an isolated pad")?;
    }
    Ok(())
}

fn iso_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.connect(9, Outside::Driven(true));
    port.sees(9, false, "its input is off")?;
    port.control(9, USUAL | ISO)?;
    port.sees(9, false, "the input is not on behind the latch")?;
    port.control(9, USUAL)?;
    port.sees(9, true, "the latch is open")
}

fn iso_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(4, UP)?;
    port.control(5, UP)?;
    port.control(5, UP | ISO)?;
    port.writes(VOLTAGE_SELECT, 1)?;
    port.block.reset();
    port.reads(VOLTAGE_SELECT, 0, "the voltage starts anew")?;
    port.reads(of(4), PIN & !ISO, "ISO stays clear")?;
    port.reads(of(5), PIN, "ISO stays set")?;
    port.has(4, false, "an open pad starts anew")?;
    port.has(5, true, "an isolated one does not")
}

fn iso_keeper(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for level in [true, false] {
        port.control(6, UP | PDE)?;
        port.block.connect(6, Outside::Driven(level));
        port.control(6, UP | PDE | ISO)?;
        port.block.connect(6, Outside::Driven(!level));
        port.has(6, !level, "an outside part drives it")?;
        port.block.connect(6, Outside::Open);
        port.has(6, level, "the pull of the moment is held")?;
    }
    Ok(())
}

/// The choice: the latch shuts first.
fn iso_race(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.control(6, UP)?;
    port.control(6, USUAL | ISO)?;
    port.has(6, true, "it stays pulled up")?;
    port.control(6, USUAL)?;
    port.has(6, false, "the latch is open")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    for (pads, last) in [(Pads::user(), 49), (Pads::flash(), 5)] {
        let mut port = Port::of(pads, wrong);
        for why in ["after a power-up", "after another one"] {
            port.reads(VOLTAGE_SELECT, 0, why)?;
            for pad in 0..=last {
                let wanted = match (last, pad) {
                    (49, 48 | 49) => 0x5A,
                    (5, 3..=5) => 0x15A,
                    (5, _) => 0x156,
                    _ => 0x116,
                };
                port.reads(of(pad), wanted, why)?;
                port.has(pad, wanted & PUE != 0, why)?;
                port.control(pad, !wanted)?;
            }
            port.writes(VOLTAGE_SELECT, 1)?;
            port.block.power_up();
        }
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-pads-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
