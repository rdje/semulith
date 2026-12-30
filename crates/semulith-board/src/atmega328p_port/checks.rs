//! The contract checks of a port, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the ports that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong, PINS};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-PORT-MAP-POS",
        obligation: "OB-PORT-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-PORT-MAP-NEG",
        obligation: "OB-PORT-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-PORT-ONE-BIT-POS",
        obligation: "OB-PORT-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-PORT-ONE-BIT-NEG",
        obligation: "OB-PORT-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::Bus(Fault::SingleBitsWriteAll)),
    },
    ContractCheck {
        id: "CHK-PORT-ABSENT-BITS-POS",
        obligation: "OB-PORT-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-PORT-ABSENT-BITS-NEG",
        obligation: "OB-PORT-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-PORT-DIRECTION-POS",
        obligation: "OB-PORT-DIRECTION",
        evidence: Evidence::Keeps(direction),
    },
    ContractCheck {
        id: "CHK-PORT-DIRECTION-NEG",
        obligation: "OB-PORT-DIRECTION",
        evidence: Evidence::Refuses(direction, Wrong::InputsDrive),
    },
    ContractCheck {
        id: "CHK-PORT-DRIVE-POS",
        obligation: "OB-PORT-DRIVE",
        evidence: Evidence::Keeps(drive),
    },
    ContractCheck {
        id: "CHK-PORT-DRIVE-NEG",
        obligation: "OB-PORT-DRIVE",
        evidence: Evidence::Refuses(drive, Wrong::DrivesTheOpposite),
    },
    ContractCheck {
        id: "CHK-PORT-PULL-UP-POS",
        obligation: "OB-PORT-PULL-UP",
        evidence: Evidence::Keeps(pull_up),
    },
    ContractCheck {
        id: "CHK-PORT-PULL-UP-NEG",
        obligation: "OB-PORT-PULL-UP",
        evidence: Evidence::Refuses(pull_up, Wrong::OutputsArePulled),
    },
    ContractCheck {
        id: "CHK-PORT-PUD-POS",
        obligation: "OB-PORT-PUD",
        evidence: Evidence::Keeps(pud),
    },
    ContractCheck {
        id: "CHK-PORT-PUD-NEG",
        obligation: "OB-PORT-PUD",
        evidence: Evidence::Refuses(pud, Wrong::PullUpsStay),
    },
    ContractCheck {
        id: "CHK-PORT-TOGGLE-POS",
        obligation: "OB-PORT-TOGGLE",
        evidence: Evidence::Keeps(toggle),
    },
    ContractCheck {
        id: "CHK-PORT-TOGGLE-NEG",
        obligation: "OB-PORT-TOGGLE",
        evidence: Evidence::Refuses(toggle, Wrong::OnlyOutputsToggle),
    },
    ContractCheck {
        id: "CHK-PORT-READ-PIN-POS",
        obligation: "OB-PORT-READ-PIN",
        evidence: Evidence::Keeps(read_pin),
    },
    ContractCheck {
        id: "CHK-PORT-READ-PIN-NEG",
        obligation: "OB-PORT-READ-PIN",
        evidence: Evidence::Refuses(read_pin, Wrong::OnlyInputsAreRead),
    },
    ContractCheck {
        id: "CHK-PORT-SYNC-POS",
        obligation: "OB-PORT-SYNC",
        evidence: Evidence::Keeps(sync),
    },
    ContractCheck {
        id: "CHK-PORT-SYNC-NEG",
        obligation: "OB-PORT-SYNC",
        evidence: Evidence::Refuses(sync, Wrong::SeesItsStoresAtOnce),
    },
    ContractCheck {
        id: "CHK-PORT-SYNC-OUTSIDE-POS",
        obligation: "OB-PORT-SYNC-OUTSIDE",
        evidence: Evidence::Keeps(sync_outside),
    },
    ContractCheck {
        id: "CHK-PORT-SYNC-OUTSIDE-NEG",
        obligation: "OB-PORT-SYNC-OUTSIDE",
        evidence: Evidence::Refuses(sync_outside, Wrong::OutsideComesLate),
    },
    ContractCheck {
        id: "CHK-PORT-INPUT-POS",
        obligation: "OB-PORT-INPUT",
        evidence: Evidence::Keeps(input),
    },
    ContractCheck {
        id: "CHK-PORT-INPUT-NEG",
        obligation: "OB-PORT-INPUT",
        evidence: Evidence::Refuses(input, Wrong::DevicesSeeItLate),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-PULL-UP-POS",
        obligation: "OB-PORT-OVERRIDE-PULL-UP",
        evidence: Evidence::Keeps(override_pull_up),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-PULL-UP-NEG",
        obligation: "OB-PORT-OVERRIDE-PULL-UP",
        evidence: Evidence::Refuses(override_pull_up, Wrong::KeepsItsPullUps),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-DIRECTION-POS",
        obligation: "OB-PORT-OVERRIDE-DIRECTION",
        evidence: Evidence::Keeps(override_direction),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-DIRECTION-NEG",
        obligation: "OB-PORT-OVERRIDE-DIRECTION",
        evidence: Evidence::Refuses(override_direction, Wrong::KeepsItsDirections),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-VALUE-POS",
        obligation: "OB-PORT-OVERRIDE-VALUE",
        evidence: Evidence::Keeps(override_value),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-VALUE-NEG",
        obligation: "OB-PORT-OVERRIDE-VALUE",
        evidence: Evidence::Refuses(override_value, Wrong::KeepsItsValues),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-INPUT-POS",
        obligation: "OB-PORT-OVERRIDE-INPUT",
        evidence: Evidence::Keeps(override_input),
    },
    ContractCheck {
        id: "CHK-PORT-OVERRIDE-INPUT-NEG",
        obligation: "OB-PORT-OVERRIDE-INPUT",
        evidence: Evidence::Refuses(override_input, Wrong::KeepsItsInputs),
    },
    ContractCheck {
        id: "CHK-PORT-SLEEP-POS",
        obligation: "OB-PORT-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-PORT-SLEEP-NEG",
        obligation: "OB-PORT-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::InputsStayOn),
    },
    ContractCheck {
        id: "CHK-PORT-TAKEN-POS",
        obligation: "OB-PORT-TAKEN",
        evidence: Evidence::Keeps(taken),
    },
    ContractCheck {
        id: "CHK-PORT-TAKEN-NEG",
        obligation: "OB-PORT-TAKEN",
        evidence: Evidence::Refuses(taken, Wrong::HasEveryPin),
    },
    ContractCheck {
        id: "CHK-PORT-TAKEN-KEEPS-POS",
        obligation: "OB-PORT-TAKEN-KEEPS",
        evidence: Evidence::Keeps(taken_keeps),
    },
    ContractCheck {
        id: "CHK-PORT-TAKEN-KEEPS-NEG",
        obligation: "OB-PORT-TAKEN-KEEPS",
        evidence: Evidence::Refuses(taken_keeps, Wrong::LosesTheStores),
    },
    ContractCheck {
        id: "CHK-PORT-RESET-POS",
        obligation: "OB-PORT-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-PORT-RESET-NEG",
        obligation: "OB-PORT-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetWaitsForTheClock),
    },
    ContractCheck {
        id: "CHK-PORT-PIN-RESET-POS",
        obligation: "OB-PORT-PIN-RESET",
        evidence: Evidence::Keeps(pin_reset),
    },
    ContractCheck {
        id: "CHK-PORT-PIN-RESET-NEG",
        obligation: "OB-PORT-PIN-RESET",
        evidence: Evidence::Refuses(pin_reset, Wrong::PinsReadHighAfterAReset),
    },
    ContractCheck {
        id: "CHK-PORT-FLOATING-POS",
        obligation: "OB-PORT-FLOATING",
        evidence: Evidence::Keeps(floating),
    },
    ContractCheck {
        id: "CHK-PORT-FLOATING-NEG",
        obligation: "OB-PORT-FLOATING",
        evidence: Evidence::Refuses(floating, Wrong::FloatingIsHigh),
    },
    ContractCheck {
        id: "CHK-PORT-AGAINST-POS",
        obligation: "OB-PORT-AGAINST",
        evidence: Evidence::Keeps(against),
    },
    ContractCheck {
        id: "CHK-PORT-AGAINST-NEG",
        obligation: "OB-PORT-AGAINST",
        evidence: Evidence::Refuses(against, Wrong::OutsideWins),
    },
];

/// Hold some pins to what they have to be.
fn are(found: u8, wanted: u8, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:#010b}, not {wanted:#010b}")
    })
}

impl Bench {
    /// Write both registers, and let the pins and `PINx` follow.
    fn set(&mut self, directions: u8, values: u8) -> Result<(), String> {
        self.store(DDR, directions)?;
        self.store(PORT, values)?;
        self.cycles(2);
        Ok(())
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle());
    }
}

/// What a device decides for the pins of `pins`.
fn decides(pins: u8, to: u8) -> Override {
    Override { pins, to }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x35)?;
    bench.reads(0, 0x35, "how the pins stand")?;
    bench.reads(1, 0x0F, "the directions")?;
    bench.reads(2, 0x35, "the levels")?;
    are(bench.block.driven(), 0x0F, "the outputs")
}

fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x0A)?;
    bench.reads(PIN, 0x0A, "how the pins stand")?;
    bench.set_bit(PIN, 0, true)?;
    bench.reads(PORT, 0x0B, "SBI toggles one bit")?;
    bench.set_bit(PIN, 1, false)?;
    bench.reads(PORT, 0x0B, "CBI toggles none")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn direction(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    are(bench.block.driven(), 0, "at the beginning")?;
    bench.set(0x15, 0)?;
    are(bench.block.driven(), 0x15, "the outputs")
}

fn drive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(PINS, 0x2C)?;
    are(bench.block.levels(), 0x2C, "the outputs")
}

fn pull_up(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x33)?;
    are(bench.block.pulled(), 0x30, "the pull-ups")?;
    are(bench.block.levels(), 0x33, "the pins")
}

fn pud(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x33)?;
    bench.block.switch_pull_ups_off(true);
    are(bench.block.pulled(), 0, "with PUD")?;
    are(bench.block.levels() & 0x0F, 0x03, "the outputs")?;
    bench.block.switch_pull_ups_off(false);
    are(bench.block.pulled(), 0x30, "without it")
}

fn toggle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x33)?;
    bench.store(PIN, 0x55)?;
    bench.reads(PORT, 0x66, "toggled")?;
    bench.reads(DDR, 0x0F, "the directions stay")
}

fn read_pin(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(0x70, 0x20);
    bench.set(0x0F, 0x05)?;
    bench.reads(PIN, 0x25, "outputs and inputs")
}

fn sync(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(PINS, 0)?;
    bench.store(PORT, 0x11)?;
    bench.cycles(1);
    are(bench.block.levels(), 0x11, "the pins after the store")?;
    bench.reads(PIN, 0, "the next instruction")?;
    bench.cycles(1);
    bench.reads(PIN, 0x11, "the one after that")
}

/// With the end of the cycle in which it comes.
fn sync_outside(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(PINS, 0);
    bench.cycles(2);
    bench.block.connect(PINS, 0x42);
    bench.reads(PIN, 0, "at once")?;
    bench.cycles(1);
    bench.reads(PIN, 0x42, "a cycle later")
}

fn input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(PINS, 0x42);
    are(bench.block.inputs(), 0x42, "without a cycle")
}

fn override_pull_up(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x03, 0x35)?;
    bench.block.decide(Overrides {
        pull_ups: decides(0x5A, 0x4A),
        ..Overrides::default()
    });
    are(bench.block.pulled(), 0x6E, "the pull-ups")?;
    bench.block.switch_pull_ups_off(true);
    are(bench.block.pulled(), 0x4A, "PUD does not count for them")
}

fn override_direction(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0)?;
    bench.block.decide(Overrides {
        directions: decides(0x3C, 0x30),
        ..Overrides::default()
    });
    are(bench.block.driven(), 0x33, "the outputs")
}

fn override_value(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x05)?;
    bench.block.decide(Overrides {
        values: decides(0x3C, 0x38),
        ..Overrides::default()
    });
    are(bench.block.driven(), 0x0F, "the outputs")?;
    are(bench.block.levels() & 0x0F, 0x09, "their levels")
}

fn override_input(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(PINS, PINS);
    bench.block.decide(Overrides {
        inputs: decides(0x0F, 0x03),
        ..Overrides::default()
    });
    are(bench.block.inputs(), 0x73, "awake")?;
    bench.block.clamp(true);
    are(bench.block.inputs() & 0x0F, 0x03, "asleep")
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(PINS, PINS);
    bench.cycles(1);
    bench.block.clamp(true);
    are(bench.block.inputs(), 0, "what the devices see")?;
    are(bench.block.levels(), PINS, "the pins themselves")?;
    bench.cycles(1);
    bench.reads(PIN, 0, "asleep")?;
    bench.block.clamp(false);
    bench.cycles(1);
    bench.reads(PIN, PINS, "awake")
}

fn taken(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(PINS, PINS)?;
    bench.block.take(0x40);
    for at in [PIN, DDR, PORT] {
        bench.reads(at, 0x3F, "the other pins")?;
    }
    are(bench.block.driven(), 0x3F, "the outputs")
}

/// The choice: they take it.
fn taken_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.take(0x40);
    bench.set(0x41, 0x41)?;
    bench.reads(DDR, 0x01, "meanwhile")?;
    bench.block.take(0);
    bench.reads(DDR, 0x41, "the direction")?;
    bench.reads(PORT, 0x41, "the level")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(0x0F, 0x33)?;
    bench.block.reset();
    are(bench.block.driven(), 0, "driven, without a clock")?;
    are(bench.block.pulled(), 0, "pulled, without a clock")?;
    bench.reads(DDR, 0, "the directions")?;
    bench.reads(PORT, 0, "the levels")?;
    bench.cycles(1);
    are(
        bench.block.driven() | bench.block.pulled(),
        0,
        "with a clock",
    )
}

/// The choice: 0, until a cycle has passed.
fn pin_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(PINS, 0x55);
    bench.cycles(1);
    bench.reads(PIN, 0x55, "before it")?;
    bench.block.reset();
    bench.reads(PIN, 0, "right after a reset")?;
    bench.cycles(1);
    bench.reads(PIN, 0x55, "a cycle later")
}

/// The choice: 0.
fn floating(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.connect(0x0F, 0x0F);
    bench.cycles(2);
    bench.reads(PIN, 0x0F, "half of the pins are held")
}

/// The choice: the chip's level.
fn against(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.set(PINS, 0x0F)?;
    bench.block.connect(0x3C, 0x30);
    are(bench.block.levels(), 0x0F, "the pins")?;
    bench.cycles(1);
    bench.reads(PIN, 0x0F, "and what is read")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-port-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
