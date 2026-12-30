//! The contract checks of the resets and the watchdog, realized (`MCU-AVR.2`).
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
        id: "CHK-RESET-MAP-POS",
        obligation: "OB-RESET-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-RESET-MAP-NEG",
        obligation: "OB-RESET-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-RESET-ABSENT-BITS-POS",
        obligation: "OB-RESET-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-RESET-ABSENT-BITS-NEG",
        obligation: "OB-RESET-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-RESET-POWER-ON-POS",
        obligation: "OB-RESET-POWER-ON",
        evidence: Evidence::Keeps(power_on),
    },
    ContractCheck {
        id: "CHK-RESET-POWER-ON-NEG",
        obligation: "OB-RESET-POWER-ON",
        evidence: Evidence::Refuses(power_on, Wrong::PowerKeepsTheFlags),
    },
    ContractCheck {
        id: "CHK-RESET-POWER-LEVEL-POS",
        obligation: "OB-RESET-POWER-LEVEL",
        evidence: Evidence::Keeps(power_level),
    },
    ContractCheck {
        id: "CHK-RESET-POWER-LEVEL-NEG",
        obligation: "OB-RESET-POWER-LEVEL",
        evidence: Evidence::Refuses(power_level, Wrong::PowerHasOneLevel),
    },
    ContractCheck {
        id: "CHK-RESET-EXTERNAL-POS",
        obligation: "OB-RESET-EXTERNAL",
        evidence: Evidence::Keeps(external),
    },
    ContractCheck {
        id: "CHK-RESET-EXTERNAL-NEG",
        obligation: "OB-RESET-EXTERNAL",
        evidence: Evidence::Refuses(external, Wrong::PinLetsGoAtOnce),
    },
    ContractCheck {
        id: "CHK-RESET-EXTERNAL-OFF-POS",
        obligation: "OB-RESET-EXTERNAL-OFF",
        evidence: Evidence::Keeps(external_off),
    },
    ContractCheck {
        id: "CHK-RESET-EXTERNAL-OFF-NEG",
        obligation: "OB-RESET-EXTERNAL-OFF",
        evidence: Evidence::Refuses(external_off, Wrong::PinAlwaysResets),
    },
    ContractCheck {
        id: "CHK-RESET-SHORT-PULSE-POS",
        obligation: "OB-RESET-SHORT-PULSE",
        evidence: Evidence::Keeps(short_pulse),
    },
    ContractCheck {
        id: "CHK-RESET-SHORT-PULSE-NEG",
        obligation: "OB-RESET-SHORT-PULSE",
        evidence: Evidence::Refuses(short_pulse, Wrong::NeedsALongPulse),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-POS",
        obligation: "OB-RESET-BROWN-OUT",
        evidence: Evidence::Keeps(brown_out),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-NEG",
        obligation: "OB-RESET-BROWN-OUT",
        evidence: Evidence::Refuses(brown_out, Wrong::SupplyIsNotWatched),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-LEVEL-POS",
        obligation: "OB-RESET-BROWN-OUT-LEVEL",
        evidence: Evidence::Keeps(brown_out_level),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-LEVEL-NEG",
        obligation: "OB-RESET-BROWN-OUT-LEVEL",
        evidence: Evidence::Refuses(brown_out_level, Wrong::LevelsInTheOtherOrder),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-WIDTH-POS",
        obligation: "OB-RESET-BROWN-OUT-WIDTH",
        evidence: Evidence::Keeps(brown_out_width),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-WIDTH-NEG",
        obligation: "OB-RESET-BROWN-OUT-WIDTH",
        evidence: Evidence::Refuses(brown_out_width, Wrong::LevelWithoutAWidth),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-RESERVED-POS",
        obligation: "OB-RESET-BROWN-OUT-RESERVED",
        evidence: Evidence::Keeps(brown_out_reserved),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-RESERVED-NEG",
        obligation: "OB-RESET-BROWN-OUT-RESERVED",
        evidence: Evidence::Refuses(brown_out_reserved, Wrong::ReservedIsNoWatch),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-ASLEEP-POS",
        obligation: "OB-RESET-BROWN-OUT-ASLEEP",
        evidence: Evidence::Keeps(brown_out_asleep),
    },
    ContractCheck {
        id: "CHK-RESET-BROWN-OUT-ASLEEP-NEG",
        obligation: "OB-RESET-BROWN-OUT-ASLEEP",
        evidence: Evidence::Refuses(brown_out_asleep, Wrong::WatchesInEverySleep),
    },
    ContractCheck {
        id: "CHK-RESET-FLAGS-POS",
        obligation: "OB-RESET-FLAGS",
        evidence: Evidence::Keeps(flags),
    },
    ContractCheck {
        id: "CHK-RESET-FLAGS-NEG",
        obligation: "OB-RESET-FLAGS",
        evidence: Evidence::Refuses(flags, Wrong::OnlyTheLastSource),
    },
    ContractCheck {
        id: "CHK-RESET-FLAGS-CLEAR-POS",
        obligation: "OB-RESET-FLAGS-CLEAR",
        evidence: Evidence::Keeps(flags_clear),
    },
    ContractCheck {
        id: "CHK-RESET-FLAGS-CLEAR-NEG",
        obligation: "OB-RESET-FLAGS-CLEAR",
        evidence: Evidence::Refuses(flags_clear, Wrong::FlagsGoWithAOne),
    },
    ContractCheck {
        id: "CHK-RESET-FLAG-ONE-POS",
        obligation: "OB-RESET-FLAG-ONE",
        evidence: Evidence::Keeps(flag_one),
    },
    ContractCheck {
        id: "CHK-RESET-FLAG-ONE-NEG",
        obligation: "OB-RESET-FLAG-ONE",
        evidence: Evidence::Refuses(flag_one, Wrong::OnesSetFlags),
    },
    ContractCheck {
        id: "CHK-RESET-TOGETHER-POS",
        obligation: "OB-RESET-TOGETHER",
        evidence: Evidence::Keeps(together),
    },
    ContractCheck {
        id: "CHK-RESET-TOGETHER-NEG",
        obligation: "OB-RESET-TOGETHER",
        evidence: Evidence::Refuses(together, Wrong::OnlyTheFirstLeavesAFlag),
    },
    ContractCheck {
        id: "CHK-RESET-REGISTERS-POS",
        obligation: "OB-RESET-REGISTERS",
        evidence: Evidence::Keeps(registers),
    },
    ContractCheck {
        id: "CHK-RESET-REGISTERS-NEG",
        obligation: "OB-RESET-REGISTERS",
        evidence: Evidence::Refuses(registers, Wrong::WatchdogStaysAsItWas),
    },
    ContractCheck {
        id: "CHK-RESET-MODES-POS",
        obligation: "OB-RESET-MODES",
        evidence: Evidence::Keeps(modes),
    },
    ContractCheck {
        id: "CHK-RESET-MODES-NEG",
        obligation: "OB-RESET-MODES",
        evidence: Evidence::Refuses(modes, Wrong::EveryEndResets),
    },
    ContractCheck {
        id: "CHK-RESET-TIME-POS",
        obligation: "OB-RESET-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-RESET-TIME-NEG",
        obligation: "OB-RESET-TIME",
        evidence: Evidence::Refuses(time, Wrong::TimesAreHalf),
    },
    ContractCheck {
        id: "CHK-RESET-TIME-RESERVED-POS",
        obligation: "OB-RESET-TIME-RESERVED",
        evidence: Evidence::Keeps(time_reserved),
    },
    ContractCheck {
        id: "CHK-RESET-TIME-RESERVED-NEG",
        obligation: "OB-RESET-TIME-RESERVED",
        evidence: Evidence::Refuses(time_reserved, Wrong::ReservedIsTheShortest),
    },
    ContractCheck {
        id: "CHK-RESET-RESTART-POS",
        obligation: "OB-RESET-RESTART",
        evidence: Evidence::Keeps(restart),
    },
    ContractCheck {
        id: "CHK-RESET-RESTART-NEG",
        obligation: "OB-RESET-RESTART",
        evidence: Evidence::Refuses(restart, Wrong::NothingRestartsIt),
    },
    ContractCheck {
        id: "CHK-RESET-RESETS-POS",
        obligation: "OB-RESET-RESETS",
        evidence: Evidence::Keeps(resets),
    },
    ContractCheck {
        id: "CHK-RESET-RESETS-NEG",
        obligation: "OB-RESET-RESETS",
        evidence: Evidence::Refuses(resets, Wrong::WatchdogLeavesNoFlag),
    },
    ContractCheck {
        id: "CHK-RESET-FLAG-POS",
        obligation: "OB-RESET-FLAG",
        evidence: Evidence::Keeps(flag),
    },
    ContractCheck {
        id: "CHK-RESET-FLAG-NEG",
        obligation: "OB-RESET-FLAG",
        evidence: Evidence::Refuses(flag, Wrong::FlagStaysWithAOne),
    },
    ContractCheck {
        id: "CHK-RESET-BOTH-POS",
        obligation: "OB-RESET-BOTH",
        evidence: Evidence::Keeps(both),
    },
    ContractCheck {
        id: "CHK-RESET-BOTH-NEG",
        obligation: "OB-RESET-BOTH",
        evidence: Evidence::Refuses(both, Wrong::InterruptsForEver),
    },
    ContractCheck {
        id: "CHK-RESET-BOTH-MISSED-POS",
        obligation: "OB-RESET-BOTH-MISSED",
        evidence: Evidence::Keeps(both_missed),
    },
    ContractCheck {
        id: "CHK-RESET-BOTH-MISSED-NEG",
        obligation: "OB-RESET-BOTH-MISSED",
        evidence: Evidence::Refuses(both_missed, Wrong::WaitsForTheInterrupt),
    },
    ContractCheck {
        id: "CHK-RESET-INTERRUPTS-GO-ON-POS",
        obligation: "OB-RESET-INTERRUPTS-GO-ON",
        evidence: Evidence::Keeps(interrupts_go_on),
    },
    ContractCheck {
        id: "CHK-RESET-INTERRUPTS-GO-ON-NEG",
        obligation: "OB-RESET-INTERRUPTS-GO-ON",
        evidence: Evidence::Refuses(interrupts_go_on, Wrong::InterruptsOnce),
    },
    ContractCheck {
        id: "CHK-RESET-ALWAYS-ON-POS",
        obligation: "OB-RESET-ALWAYS-ON",
        evidence: Evidence::Keeps(always_on),
    },
    ContractCheck {
        id: "CHK-RESET-ALWAYS-ON-NEG",
        obligation: "OB-RESET-ALWAYS-ON",
        evidence: Evidence::Refuses(always_on, Wrong::FuseLocksNothing),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-KEY-POS",
        obligation: "OB-RESET-CHANGE-KEY",
        evidence: Evidence::Keeps(change_key),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-KEY-NEG",
        obligation: "OB-RESET-CHANGE-KEY",
        evidence: Evidence::Refuses(change_key, Wrong::ChangesWithoutTheKey),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-WINDOW-POS",
        obligation: "OB-RESET-CHANGE-WINDOW",
        evidence: Evidence::Keeps(change_window),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-WINDOW-NEG",
        obligation: "OB-RESET-CHANGE-WINDOW",
        evidence: Evidence::Refuses(change_window, Wrong::KeyStays),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-FREE-POS",
        obligation: "OB-RESET-CHANGE-FREE",
        evidence: Evidence::Keeps(change_free),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-FREE-NEG",
        obligation: "OB-RESET-CHANGE-FREE",
        evidence: Evidence::Refuses(change_free, Wrong::EverythingNeedsTheKey),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-AGAIN-POS",
        obligation: "OB-RESET-CHANGE-AGAIN",
        evidence: Evidence::Keeps(change_again),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-AGAIN-NEG",
        obligation: "OB-RESET-CHANGE-AGAIN",
        evidence: Evidence::Refuses(change_again, Wrong::KeyDoesNotRenew),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-TWICE-POS",
        obligation: "OB-RESET-CHANGE-TWICE",
        evidence: Evidence::Keeps(change_twice),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-TWICE-NEG",
        obligation: "OB-RESET-CHANGE-TWICE",
        evidence: Evidence::Refuses(change_twice, Wrong::KeyIsGoodForTwo),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-SHORTER-POS",
        obligation: "OB-RESET-CHANGE-SHORTER",
        evidence: Evidence::Keeps(change_shorter),
    },
    ContractCheck {
        id: "CHK-RESET-CHANGE-SHORTER-NEG",
        obligation: "OB-RESET-CHANGE-SHORTER",
        evidence: Evidence::Refuses(change_shorter, Wrong::ShorterTimesBeginAnew),
    },
    ContractCheck {
        id: "CHK-RESET-FORCED-POS",
        obligation: "OB-RESET-FORCED",
        evidence: Evidence::Keeps(forced),
    },
    ContractCheck {
        id: "CHK-RESET-FORCED-NEG",
        obligation: "OB-RESET-FORCED",
        evidence: Evidence::Refuses(forced, Wrong::FlagForcesNothing),
    },
    ContractCheck {
        id: "CHK-RESET-COUNT-STOPPED-POS",
        obligation: "OB-RESET-COUNT-STOPPED",
        evidence: Evidence::Keeps(count_stopped),
    },
    ContractCheck {
        id: "CHK-RESET-COUNT-STOPPED-NEG",
        obligation: "OB-RESET-COUNT-STOPPED",
        evidence: Evidence::Refuses(count_stopped, Wrong::CountsWhileStopped),
    },
    ContractCheck {
        id: "CHK-RESET-AT-ONCE-POS",
        obligation: "OB-RESET-AT-ONCE",
        evidence: Evidence::Keeps(at_once),
    },
    ContractCheck {
        id: "CHK-RESET-AT-ONCE-NEG",
        obligation: "OB-RESET-AT-ONCE",
        evidence: Evidence::Refuses(at_once, Wrong::WdrComesLater),
    },
];

/// The shipped chip with other fuses for the pin, the watchdog and the supply.
fn fuses(high: u8, extended: u8) -> Fuses {
    Fuses {
        high,
        extended,
        ..Fuses::SHIPPED
    }
}

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

/// WDCE and WDE.
const KEY: u8 = CHANGE | RESETS;

impl Bench {
    /// A chip at 5 V with these fuses.
    fn powered(wrong: Option<Wrong>, fuses: Fuses) -> Self {
        let mut bench = Self::with(wrong, fuses);
        bench.block.set_supply(5000);
        bench
    }

    /// The flags of a chip that is not held.
    fn runs(&mut self, causes: u8, why: &str) -> Result<(), String> {
        same(self.block.reset.is_held(), false, &format!("{why}, held"))?;
        self.reads(MCUSR, causes, why)
    }

    /// The sequence, with this for its second store.
    fn sequence(&mut self, control: u8) -> Result<(), String> {
        self.store(WDTCSR, KEY)?;
        self.store(WDTCSR, control)
    }

    /// Let the oscillator run until the watchdog does something. After how many cycles, and whether it was a reset.
    fn ends(&mut self) -> Option<(u32, bool)> {
        let flag = self.block.reset.control & FLAG;
        (1..=1 << 21).find_map(|cycles| {
            let is_reset = self.block.tick();
            (is_reset || self.block.reset.control & FLAG != flag).then_some((cycles, is_reset))
        })
    }

    fn quiet(&mut self, cycles: u32, why: &str) -> Result<(), String> {
        let flag = self.block.reset.control & FLAG;
        let is_quiet =
            (0..cycles).all(|_| !self.block.tick()) && self.block.reset.control & FLAG == flag;
        held(is_quiet, || {
            format!("{why}: the watchdog does something within {cycles} cycles")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(MCUSR, 1, "PORF")?;
    bench.reads(WDTCSR, 0, "the watchdog is off")?;
    bench.store(WDTCSR, 0x40)?;
    bench.store(MCUSR, 0)?;
    bench.reads(MCUSR, 0, "cleared")?;
    bench.reads(WDTCSR, 0x40, "WDIE")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn power_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, Fuses::SHIPPED);
    same(bench.block.reset.is_held(), true, "without a supply")?;
    bench.block.set_supply(900);
    same(bench.block.reset.is_held(), true, "at 0.9 V")?;
    bench.block.set_supply(5000);
    bench.runs(1, "at 5 V")?;
    bench.block.set_pin(false);
    bench.block.set_pin(true);
    same(bench.block.set_supply(200), true, "at 0.2 V a reset begins")?;
    bench.block.set_supply(5000);
    bench.runs(1, "only PORF")
}

/// The choice: 1.4 V up and 1.3 V down.
fn power_level(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, Fuses::SHIPPED);
    for (millivolts, is_held) in [
        (1399, true),
        (1400, false),
        (1300, false),
        (1299, true),
        (1399, true),
        (1400, false),
    ] {
        bench.block.set_supply(millivolts);
        same(
            bench.block.reset.is_held(),
            is_held,
            &format!("at {millivolts} mV"),
        )?;
    }
    Ok(())
}

fn external(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(MCUSR, 0)?;
    same(bench.block.set_pin(false), true, "a reset begins")?;
    bench.block.cycle();
    same(bench.block.reset.is_held(), true, "the pin is low")?;
    same(bench.block.set_pin(false), false, "it does not begin twice")?;
    same(bench.block.set_pin(true), false, "nor when it ends")?;
    bench.runs(EXTERNAL, "EXTRF")
}

fn external_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::powered(wrong, fuses(0x59, 0xFF));
    same(bench.block.set_pin(false), false, "the pin is low")?;
    bench.runs(POWER_ON, "nothing happens")
}

/// The choice: it does.
fn short_pulse(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::powered(wrong, fuses(0xD9, 0xFC));
    same(bench.block.set_pin(false), true, "low")?;
    bench.block.set_pin(true);
    same(bench.block.set_supply(3000), true, "a dip")?;
    bench.block.set_supply(5000);
    bench.runs(POWER_ON | EXTERNAL | BROWN_OUT, "both count")
}

fn brown_out(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::powered(wrong, fuses(0xD9, 0xFC));
    bench.store(MCUSR, 0)?;
    same(bench.block.set_supply(4000), true, "a reset begins")?;
    same(bench.block.reset.is_held(), true, "at 4 V")?;
    same(
        bench.block.set_supply(3500),
        false,
        "it does not begin twice",
    )?;
    same(bench.block.set_supply(5000), false, "nor when it ends")?;
    bench.runs(BROWN_OUT, "BORF")
}

fn brown_out_level(wrong: Option<Wrong>) -> Result<(), String> {
    for (extended, lowest) in [(0xFF, 0), (0xFE, 1800), (0xFD, 2700), (0xFC, 4300)] {
        for millivolts in [1700, 1900, 2600, 2800, 4200, 4400] {
            let mut bench = Bench::powered(wrong, fuses(0xD9, extended));
            let begins = bench.block.set_supply(millivolts);
            same(
                begins,
                millivolts < lowest,
                &format!("{extended:#x} at {millivolts} mV"),
            )?;
        }
    }
    Ok(())
}

fn brown_out_width(wrong: Option<Wrong>) -> Result<(), String> {
    for (extended, level) in [(0xFE, 1800), (0xFD, 2700), (0xFC, 4300)] {
        let mut bench = Bench::powered(wrong, fuses(0xD9, extended));
        for (millivolts, is_held) in [
            (level - 25, false),
            (level - 26, true),
            (level + 24, true),
            (level + 25, false),
            (level - 25, false),
        ] {
            bench.block.set_supply(millivolts);
            same(
                bench.block.reset.is_held(),
                is_held,
                &format!("{extended:#x} at {millivolts} mV"),
            )?;
        }
    }
    Ok(())
}

/// The choice: the highest level.
fn brown_out_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    for extended in 0xF8..=0xFB {
        let mut bench = Bench::powered(wrong, fuses(0xD9, extended));
        same(
            bench.block.set_supply(4400),
            false,
            &format!("{extended:#x} at 4.4 V"),
        )?;
        same(
            bench.block.set_supply(4200),
            true,
            &format!("{extended:#x} at 4.2 V"),
        )?;
    }
    Ok(())
}

fn brown_out_asleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::powered(wrong, fuses(0xD9, 0xFD));
    same(bench.block.watch(false), false, "the watch is off")?;
    same(bench.block.set_supply(2000), false, "at 2 V")?;
    bench.runs(POWER_ON, "the chip sleeps on")?;
    same(
        bench.block.watch(true),
        true,
        "it is on again, and a reset begins",
    )
}

fn flags(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::powered(wrong, fuses(0xD9, 0xFD));
    bench.block.set_pin(false);
    bench.block.cycle();
    bench.block.set_pin(true);
    bench.runs(POWER_ON | EXTERNAL, "the pin")?;
    bench.block.set_supply(2000);
    bench.block.set_supply(5000);
    bench.runs(POWER_ON | EXTERNAL | BROWN_OUT, "the supply")?;
    bench.store(WDTCSR, RESETS)?;
    same(bench.ends().map(|end| end.1), Some(true), "the watchdog")?;
    bench.runs(15, "all four")
}

fn flags_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.block.set_pin(false);
    bench.block.cycle();
    bench.block.set_pin(true);
    bench.store(MCUSR, 0xFE)?;
    bench.reads(MCUSR, EXTERNAL, "one of two")?;
    bench.store(MCUSR, 0)?;
    bench.reads(MCUSR, 0, "all")
}

/// The choice: nothing.
fn flag_one(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(MCUSR, 0xFF)?;
    bench.reads(MCUSR, POWER_ON, "ones")
}

/// The choice: each does.
fn together(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, fuses(0xD9, 0xFC));
    bench.block.set_pin(false);
    bench.block.set_supply(3000);
    bench.block.set_supply(5000);
    bench.block.cycle();
    same(bench.block.reset.is_held(), true, "the pin is still low")?;
    bench.block.set_pin(true);
    bench.runs(POWER_ON | EXTERNAL | BROWN_OUT, "three sources")
}

fn registers(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.sequence(0x6A)?;
    bench.reads(WDTCSR, 0x6A, "WDIE, WDE and a long time")?;
    bench.store(WDTCSR, KEY | 0x40)?;
    bench.block.set_pin(false);
    bench.block.cycle();
    bench.block.set_pin(true);
    bench.reads(WDTCSR, 0, "after a reset by the pin")?;
    bench.store(WDTCSR, RESETS)?;
    same(bench.ends(), Some((2048, true)), "the watchdog")?;
    bench.reads(WDTCSR, RESETS, "after a reset by the watchdog")?;
    bench.block.set_pin(false);
    bench.block.set_pin(true);
    bench.reads(WDTCSR, RESETS, "WDRF is still 1")
}

fn modes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.quiet(10_000, "stopped")?;
    bench.store(WDTCSR, INTERRUPTS)?;
    same(bench.ends(), Some((2048, false)), "WDIE")?;
    bench.reads(WDTCSR, FLAG | INTERRUPTS, "WDIF")?;
    bench.quiet(10_000, "never a reset")?;
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, RESETS)?;
    same(bench.ends(), Some((2048, true)), "WDE")
}

fn time(wrong: Option<Wrong>) -> Result<(), String> {
    for select in 0..=9_u8 {
        let mut bench = Bench::new(wrong);
        bench.sequence(RESETS | (select & 8) << 2 | select & 7)?;
        same(
            bench.ends(),
            Some((2048 << select, true)),
            &format!("WDP at {select}"),
        )?;
    }
    Ok(())
}

/// The choice: the longest.
fn time_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    for select in 10..=15_u8 {
        let mut bench = Bench::new(wrong);
        bench.sequence(RESETS | 0x20 | select & 7)?;
        same(
            bench.ends(),
            Some((1 << 20, true)),
            &format!("WDP at {select}"),
        )?;
    }
    Ok(())
}

fn restart(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, RESETS)?;
    for _ in 0..5 {
        bench.quiet(2000, "the program works")?;
        bench.block.restart_the_watchdog();
    }
    bench.quiet(2, "a little later")?;
    same(bench.ends(), Some((2046, true)), "it hangs")
}

fn resets(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(MCUSR, 0)?;
    bench.sequence(RESETS | 3)?;
    same(
        bench.ends(),
        Some((2048 << 3, true)),
        "the time of the program",
    )?;
    for _ in 0..3 {
        bench.runs(WATCHDOG, "WDRF")?;
        same(bench.ends(), Some((2048, true)), "and again")?;
    }
    Ok(())
}

fn flag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let asks = |bench: &mut Bench| bench.block.reset.requests();
    bench.store(WDTCSR, INTERRUPTS)?;
    same(asks(&mut bench), false, "nothing has happened")?;
    bench.ends();
    same(asks(&mut bench), true, "the time is over")?;
    bench.store(WDTCSR, 0)?;
    same(asks(&mut bench), false, "WDIE is 0")?;
    bench.reads(WDTCSR, FLAG, "the flag waits")?;
    bench.store(WDTCSR, INTERRUPTS)?;
    same(asks(&mut bench), true, "WDIE is 1 again")?;
    bench.block.taken();
    same(asks(&mut bench), false, "the interrupt is taken")?;
    bench.ends();
    bench.store(WDTCSR, FLAG | INTERRUPTS)?;
    bench.reads(WDTCSR, INTERRUPTS, "a one is written")
}

fn both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, INTERRUPTS | RESETS)?;
    same(bench.ends(), Some((2048, false)), "the first time")?;
    bench.block.taken();
    bench.reads(WDTCSR, RESETS, "WDIE and WDIF")?;
    same(bench.ends(), Some((2048, true)), "the second time")
}

fn both_missed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, INTERRUPTS | RESETS)?;
    same(bench.ends(), Some((2048, false)), "the first time")?;
    same(
        bench.ends(),
        Some((2048, true)),
        "nobody has taken the interrupt",
    )
}

fn interrupts_go_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, INTERRUPTS)?;
    for _ in 0..3 {
        same(bench.ends(), Some((2048, false)), "each time")?;
        bench.block.taken();
        bench.reads(WDTCSR, INTERRUPTS, "WDIE stays")?;
    }
    Ok(())
}

fn always_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::powered(wrong, fuses(0xC9, 0xFF));
    bench.reads(WDTCSR, RESETS, "in the beginning")?;
    bench.store(WDTCSR, INTERRUPTS)?;
    bench.reads(WDTCSR, RESETS, "WDIE stays 0")?;
    bench.sequence(INTERRUPTS | 1)?;
    bench.reads(WDTCSR, RESETS | 1, "only the time changes")?;
    same(bench.ends(), Some((4096, true)), "it resets the chip")
}

fn change_key(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, RESETS | 0x27)?;
    bench.reads(WDTCSR, RESETS, "the time stays")?;
    for no_key in [0, RESETS, CHANGE, CHANGE | INTERRUPTS] {
        bench.store(WDTCSR, no_key)?;
        bench.store(WDTCSR, 5)?;
        bench.reads(
            WDTCSR,
            RESETS,
            &format!("after {no_key:#x}, which is no key"),
        )?;
    }
    bench.store(WDTCSR, KEY | 0x27)?;
    bench.reads(WDTCSR, KEY, "the key alone changes nothing")?;
    bench.store(WDTCSR, 0x25)?;
    bench.reads(WDTCSR, 0x25, "with the key")
}

fn change_window(wrong: Option<Wrong>) -> Result<(), String> {
    for (cycles, is_late) in [(0, false), (3, false), (4, true), (9, true)] {
        let mut bench = Bench::new(wrong);
        bench.store(WDTCSR, KEY)?;
        (0..cycles).for_each(|_| bench.block.cycle());
        let has_key = bench.load(WDTCSR)? & CHANGE != 0;
        same(has_key, !is_late, &format!("WDCE after {cycles} cycles"))?;
        bench.store(WDTCSR, 3)?;
        bench.reads(
            WDTCSR,
            if is_late { RESETS } else { 3 },
            &format!("a store after {cycles} cycles"),
        )?;
    }
    Ok(())
}

fn change_free(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, INTERRUPTS)?;
    bench.reads(WDTCSR, INTERRUPTS, "WDIE")?;
    bench.store(WDTCSR, RESETS)?;
    bench.reads(WDTCSR, RESETS, "WDE, and WDIE at 0")
}

/// The choice: it does.
fn change_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, KEY)?;
    (0..2).for_each(|_| bench.block.cycle());
    bench.store(WDTCSR, KEY)?;
    (0..3).for_each(|_| bench.block.cycle());
    bench.store(WDTCSR, 6)?;
    bench.reads(WDTCSR, 6, "seven cycles after the first one")
}

/// The choice: it cannot.
fn change_twice(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.sequence(RESETS | 6)?;
    bench.store(WDTCSR, 1)?;
    bench.reads(WDTCSR, RESETS | 6, "the third store")
}

fn change_shorter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.sequence(RESETS | 1)?;
    bench.quiet(3000, "the longer time")?;
    bench.sequence(RESETS)?;
    same(bench.ends(), Some((1, true)), "the shorter one is over")
}

fn forced(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, RESETS)?;
    bench.ends();
    bench.sequence(4)?;
    bench.reads(WDTCSR, RESETS | 4, "WDRF holds it")?;
    bench.store(MCUSR, 0)?;
    bench.reads(WDTCSR, RESETS | 4, "it stays without WDRF")?;
    bench.sequence(0)?;
    bench.reads(WDTCSR, 0, "and goes with the sequence")
}

/// The choice: it stands still, and a reset sets it to 0.
fn count_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.quiet(1000, "stopped")?;
    bench.store(WDTCSR, RESETS)?;
    bench.quiet(1000, "on")?;
    bench.sequence(0)?;
    bench.quiet(500, "stopped again")?;
    bench.store(WDTCSR, RESETS)?;
    same(bench.ends(), Some((1048, true)), "it goes on where it was")?;
    bench.quiet(1000, "on")?;
    bench.block.set_pin(false);
    bench.quiet(5000, "held")?;
    bench.block.set_pin(true);
    same(bench.ends(), Some((2048, true)), "a reset sets it to 0")
}

/// The choice: no time.
fn at_once(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(WDTCSR, INTERRUPTS)?;
    bench.quiet(2047, "almost")?;
    bench.block.restart_the_watchdog();
    bench.quiet(2047, "almost, after WDR")?;
    same(bench.ends(), Some((1, false)), "the last cycle")?;
    same(bench.block.reset.requests(), true, "it asks at once")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-reset-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
