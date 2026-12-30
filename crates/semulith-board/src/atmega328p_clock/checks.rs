//! The contract checks of the clock, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the clocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong, FACTORY};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-CLOCK-MAP-POS",
        obligation: "OB-CLOCK-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-CLOCK-MAP-NEG",
        obligation: "OB-CLOCK-MAP",
        evidence: Evidence::Refuses(map, Wrong::ModuleAndCalibrationExchanged),
    },
    ContractCheck {
        id: "CHK-CLOCK-ABSENT-BITS-POS",
        obligation: "OB-CLOCK-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-CLOCK-ABSENT-BITS-NEG",
        obligation: "OB-CLOCK-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-POS",
        obligation: "OB-CLOCK-SOURCE",
        evidence: Evidence::Keeps(source),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-NEG",
        obligation: "OB-CLOCK-SOURCE",
        evidence: Evidence::Refuses(source, Wrong::WatchCrystalAsInTheText),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-RESERVED-POS",
        obligation: "OB-CLOCK-SOURCE-RESERVED",
        evidence: Evidence::Keeps(source_reserved),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-RESERVED-NEG",
        obligation: "OB-CLOCK-SOURCE-RESERVED",
        evidence: Evidence::Refuses(source_reserved, Wrong::ReservedIsOutside),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-RATE-POS",
        obligation: "OB-CLOCK-SOURCE-RATE",
        evidence: Evidence::Keeps(source_rate),
    },
    ContractCheck {
        id: "CHK-CLOCK-SOURCE-RATE-NEG",
        obligation: "OB-CLOCK-SOURCE-RATE",
        evidence: Evidence::Refuses(source_rate, Wrong::InsideIs1Megahertz),
    },
    ContractCheck {
        id: "CHK-CLOCK-OUTPUT-POS",
        obligation: "OB-CLOCK-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-CLOCK-OUTPUT-NEG",
        obligation: "OB-CLOCK-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::GivesNoClock),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-POS",
        obligation: "OB-CLOCK-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-NEG",
        obligation: "OB-CLOCK-START",
        evidence: Evidence::Refuses(start, Wrong::KIsAThousand),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-RESET-POS",
        obligation: "OB-CLOCK-START-RESET",
        evidence: Evidence::Keeps(start_reset),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-RESET-NEG",
        obligation: "OB-CLOCK-START-RESET",
        evidence: Evidence::Refuses(start_reset, Wrong::ResetForgetsTheStart),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-NO-PIN-POS",
        obligation: "OB-CLOCK-START-NO-PIN",
        evidence: Evidence::Keeps(start_no_pin),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-NO-PIN-NEG",
        obligation: "OB-CLOCK-START-NO-PIN",
        evidence: Evidence::Refuses(start_no_pin, Wrong::ForgetsTheMissingPin),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-RESERVED-POS",
        obligation: "OB-CLOCK-START-RESERVED",
        evidence: Evidence::Keeps(start_reserved),
    },
    ContractCheck {
        id: "CHK-CLOCK-START-RESERVED-NEG",
        obligation: "OB-CLOCK-START-RESERVED",
        evidence: Evidence::Refuses(start_reserved, Wrong::ReservedIsNoDelay),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-POS",
        obligation: "OB-CLOCK-DIVIDE",
        evidence: Evidence::Keeps(divide),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-NEG",
        obligation: "OB-CLOCK-DIVIDE",
        evidence: Evidence::Refuses(divide, Wrong::DividesTwiceAsMuch),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-RESERVED-POS",
        obligation: "OB-CLOCK-DIVIDE-RESERVED",
        evidence: Evidence::Keeps(divide_reserved),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-RESERVED-NEG",
        obligation: "OB-CLOCK-DIVIDE-RESERVED",
        evidence: Evidence::Refuses(divide_reserved, Wrong::ReservedDividesBy256),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-FIRST-POS",
        obligation: "OB-CLOCK-DIVIDE-FIRST",
        evidence: Evidence::Keeps(divide_first),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-FIRST-NEG",
        obligation: "OB-CLOCK-DIVIDE-FIRST",
        evidence: Evidence::Refuses(divide_first, Wrong::BeginsUndivided),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-KEY-POS",
        obligation: "OB-CLOCK-DIVIDE-KEY",
        evidence: Evidence::Keeps(divide_key),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-KEY-NEG",
        obligation: "OB-CLOCK-DIVIDE-KEY",
        evidence: Evidence::Refuses(divide_key, Wrong::DividesWithoutTheKey),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-WINDOW-POS",
        obligation: "OB-CLOCK-DIVIDE-WINDOW",
        evidence: Evidence::Keeps(divide_window),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-WINDOW-NEG",
        obligation: "OB-CLOCK-DIVIDE-WINDOW",
        evidence: Evidence::Refuses(divide_window, Wrong::KeyStays),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-AGAIN-POS",
        obligation: "OB-CLOCK-DIVIDE-AGAIN",
        evidence: Evidence::Keeps(divide_again),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-AGAIN-NEG",
        obligation: "OB-CLOCK-DIVIDE-AGAIN",
        evidence: Evidence::Refuses(divide_again, Wrong::KeyStartsAgain),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-SWITCH-POS",
        obligation: "OB-CLOCK-DIVIDE-SWITCH",
        evidence: Evidence::Keeps(divide_switch),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-SWITCH-NEG",
        obligation: "OB-CLOCK-DIVIDE-SWITCH",
        evidence: Evidence::Refuses(divide_switch, Wrong::DividesAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-TIME-POS",
        obligation: "OB-CLOCK-DIVIDE-TIME",
        evidence: Evidence::Keeps(divide_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-TIME-NEG",
        obligation: "OB-CLOCK-DIVIDE-TIME",
        evidence: Evidence::Refuses(divide_time, Wrong::SwitchesAsLateAsItCan),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-BOTH-POS",
        obligation: "OB-CLOCK-DIVIDE-BOTH",
        evidence: Evidence::Keeps(divide_both),
    },
    ContractCheck {
        id: "CHK-CLOCK-DIVIDE-BOTH-NEG",
        obligation: "OB-CLOCK-DIVIDE-BOTH",
        evidence: Evidence::Refuses(divide_both, Wrong::BothBitsEndTheKey),
    },
    ContractCheck {
        id: "CHK-CLOCK-CALIBRATE-POS",
        obligation: "OB-CLOCK-CALIBRATE",
        evidence: Evidence::Keeps(calibrate),
    },
    ContractCheck {
        id: "CHK-CLOCK-CALIBRATE-NEG",
        obligation: "OB-CLOCK-CALIBRATE",
        evidence: Evidence::Refuses(calibrate, Wrong::CalibrationIsZero),
    },
    ContractCheck {
        id: "CHK-CLOCK-CALIBRATE-RATE-POS",
        obligation: "OB-CLOCK-CALIBRATE-RATE",
        evidence: Evidence::Keeps(calibrate_rate),
    },
    ContractCheck {
        id: "CHK-CLOCK-CALIBRATE-RATE-NEG",
        obligation: "OB-CLOCK-CALIBRATE-RATE",
        evidence: Evidence::Refuses(calibrate_rate, Wrong::CalibrationChangesTheRate),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-POS",
        obligation: "OB-CLOCK-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-NEG",
        obligation: "OB-CLOCK-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::SleepsWithoutTheBit),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-MODES-POS",
        obligation: "OB-CLOCK-SLEEP-MODES",
        evidence: Evidence::Keeps(sleep_modes),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-MODES-NEG",
        obligation: "OB-CLOCK-SLEEP-MODES",
        evidence: Evidence::Refuses(sleep_modes, Wrong::SavesInsteadOfGoingDown),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-RESERVED-POS",
        obligation: "OB-CLOCK-SLEEP-RESERVED",
        evidence: Evidence::Keeps(sleep_reserved),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-RESERVED-NEG",
        obligation: "OB-CLOCK-SLEEP-RESERVED",
        evidence: Evidence::Refuses(sleep_reserved, Wrong::ReservedIsIdle),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-STANDBY-POS",
        obligation: "OB-CLOCK-SLEEP-STANDBY",
        evidence: Evidence::Keeps(sleep_standby),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-STANDBY-NEG",
        obligation: "OB-CLOCK-SLEEP-STANDBY",
        evidence: Evidence::Refuses(sleep_standby, Wrong::StandbyNeedsACrystal),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUNNING-POS",
        obligation: "OB-CLOCK-RUNNING",
        evidence: Evidence::Keeps(running),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUNNING-NEG",
        obligation: "OB-CLOCK-RUNNING",
        evidence: Evidence::Refuses(running, Wrong::DevicesRunInNoiseReduction),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUNNING-SOURCE-POS",
        obligation: "OB-CLOCK-RUNNING-SOURCE",
        evidence: Evidence::Keeps(running_source),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUNNING-SOURCE-NEG",
        obligation: "OB-CLOCK-RUNNING-SOURCE",
        evidence: Evidence::Refuses(running_source, Wrong::SourceStopsInStandby),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUNNING-TIMER2-POS",
        obligation: "OB-CLOCK-RUNNING-TIMER2",
        evidence: Evidence::Keeps(running_timer2),
    },
    ContractCheck {
        id: "CHK-CLOCK-RUNNING-TIMER2-NEG",
        obligation: "OB-CLOCK-RUNNING-TIMER2",
        evidence: Evidence::Refuses(running_timer2, Wrong::Timer2StopsInPowerSave),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-TIMER2-POS",
        obligation: "OB-CLOCK-SLEEP-TIMER2",
        evidence: Evidence::Keeps(sleep_timer2),
    },
    ContractCheck {
        id: "CHK-CLOCK-SLEEP-TIMER2-NEG",
        obligation: "OB-CLOCK-SLEEP-TIMER2",
        evidence: Evidence::Refuses(sleep_timer2, Wrong::Timer2NeedsItsOwnClock),
    },
    ContractCheck {
        id: "CHK-CLOCK-WAKE-POS",
        obligation: "OB-CLOCK-WAKE",
        evidence: Evidence::Keeps(wake),
    },
    ContractCheck {
        id: "CHK-CLOCK-WAKE-NEG",
        obligation: "OB-CLOCK-WAKE",
        evidence: Evidence::Refuses(wake, Wrong::EverythingWakes),
    },
    ContractCheck {
        id: "CHK-CLOCK-WAKE-TIME-POS",
        obligation: "OB-CLOCK-WAKE-TIME",
        evidence: Evidence::Keeps(wake_time),
    },
    ContractCheck {
        id: "CHK-CLOCK-WAKE-TIME-NEG",
        obligation: "OB-CLOCK-WAKE-TIME",
        evidence: Evidence::Refuses(wake_time, Wrong::WakesAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-WAKE-SHALLOW-POS",
        obligation: "OB-CLOCK-WAKE-SHALLOW",
        evidence: Evidence::Keeps(wake_shallow),
    },
    ContractCheck {
        id: "CHK-CLOCK-WAKE-SHALLOW-NEG",
        obligation: "OB-CLOCK-WAKE-SHALLOW",
        evidence: Evidence::Refuses(wake_shallow, Wrong::IdleNeedsSixCyclesToo),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-KEY-POS",
        obligation: "OB-CLOCK-SUPPLY-KEY",
        evidence: Evidence::Keeps(supply_key),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-KEY-NEG",
        obligation: "OB-CLOCK-SUPPLY-KEY",
        evidence: Evidence::Refuses(supply_key, Wrong::NeedsNoKeyForTheSupply),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-ACTIVE-POS",
        obligation: "OB-CLOCK-SUPPLY-ACTIVE",
        evidence: Evidence::Keeps(supply_active),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-ACTIVE-NEG",
        obligation: "OB-CLOCK-SUPPLY-ACTIVE",
        evidence: Evidence::Refuses(supply_active, Wrong::SupplyBitStays),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-SLEEP-POS",
        obligation: "OB-CLOCK-SUPPLY-SLEEP",
        evidence: Evidence::Keeps(supply_sleep),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-SLEEP-NEG",
        obligation: "OB-CLOCK-SUPPLY-SLEEP",
        evidence: Evidence::Refuses(supply_sleep, Wrong::IdleLeavesTheSupply),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-WAKE-POS",
        obligation: "OB-CLOCK-SUPPLY-WAKE",
        evidence: Evidence::Keeps(supply_wake),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-WAKE-NEG",
        obligation: "OB-CLOCK-SUPPLY-WAKE",
        evidence: Evidence::Refuses(supply_wake, Wrong::SupplyIsBackAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-READS-POS",
        obligation: "OB-CLOCK-SUPPLY-READS",
        evidence: Evidence::Keeps(supply_reads),
    },
    ContractCheck {
        id: "CHK-CLOCK-SUPPLY-READS-NEG",
        obligation: "OB-CLOCK-SUPPLY-READS",
        evidence: Evidence::Refuses(supply_reads, Wrong::SupplyKeyIsHidden),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-POS",
        obligation: "OB-CLOCK-VECTORS",
        evidence: Evidence::Keeps(vectors),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-NEG",
        obligation: "OB-CLOCK-VECTORS",
        evidence: Evidence::Refuses(vectors, Wrong::VectorsStay),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-KEY-POS",
        obligation: "OB-CLOCK-VECTORS-KEY",
        evidence: Evidence::Keeps(vectors_key),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-KEY-NEG",
        obligation: "OB-CLOCK-VECTORS-KEY",
        evidence: Evidence::Refuses(vectors_key, Wrong::MovesWithoutTheKey),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-HOLD-POS",
        obligation: "OB-CLOCK-VECTORS-HOLD",
        evidence: Evidence::Keeps(vectors_hold),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-HOLD-NEG",
        obligation: "OB-CLOCK-VECTORS-HOLD",
        evidence: Evidence::Refuses(vectors_hold, Wrong::InterruptsComeBetween),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-AGAIN-POS",
        obligation: "OB-CLOCK-VECTORS-AGAIN",
        evidence: Evidence::Keeps(vectors_again),
    },
    ContractCheck {
        id: "CHK-CLOCK-VECTORS-AGAIN-NEG",
        obligation: "OB-CLOCK-VECTORS-AGAIN",
        evidence: Evidence::Refuses(vectors_again, Wrong::VectorsKeyDoesNotRenew),
    },
    ContractCheck {
        id: "CHK-CLOCK-PULL-UPS-POS",
        obligation: "OB-CLOCK-PULL-UPS",
        evidence: Evidence::Keeps(pull_ups),
    },
    ContractCheck {
        id: "CHK-CLOCK-PULL-UPS-NEG",
        obligation: "OB-CLOCK-PULL-UPS",
        evidence: Evidence::Refuses(pull_ups, Wrong::PullUpsNeedTheKey),
    },
    ContractCheck {
        id: "CHK-CLOCK-SHUT-POS",
        obligation: "OB-CLOCK-SHUT",
        evidence: Evidence::Keeps(shut),
    },
    ContractCheck {
        id: "CHK-CLOCK-SHUT-NEG",
        obligation: "OB-CLOCK-SHUT",
        evidence: Evidence::Refuses(shut, Wrong::ShutsNothing),
    },
    ContractCheck {
        id: "CHK-CLOCK-SHUT-TIMER2-POS",
        obligation: "OB-CLOCK-SHUT-TIMER2",
        evidence: Evidence::Keeps(shut_timer2),
    },
    ContractCheck {
        id: "CHK-CLOCK-SHUT-TIMER2-NEG",
        obligation: "OB-CLOCK-SHUT-TIMER2",
        evidence: Evidence::Refuses(shut_timer2, Wrong::ShutsTimer2Always),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESET-POS",
        obligation: "OB-CLOCK-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-CLOCK-RESET-NEG",
        obligation: "OB-CLOCK-RESET",
        evidence: Evidence::Refuses(reset, Wrong::SleepsThroughAReset),
    },
];

/// SM2 to SM0 of the modes, with SE.
const IDLE: u8 = 0b0001;
const NOISE_REDUCTION: u8 = 0b0011;
const POWER_DOWN: u8 = 0b0101;
const POWER_SAVE: u8 = 0b0111;
const STANDBY: u8 = 0b1101;
const EXTENDED_STANDBY: u8 = 0b1111;

/// The shipped chip with another low byte.
fn low(low: u8) -> Fuses {
    Fuses {
        low,
        ..Fuses::SHIPPED
    }
}

/// A chip whose supply is watched, with a clock from outside.
const WATCHED: Fuses = Fuses {
    low: 0xE0,
    high: 0xD9,
    extended: 0xFD,
};

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

impl Bench {
    fn pass(&mut self, cycles: u32) -> u32 {
        (0..cycles).map(|_| self.block.cycle()).sum()
    }

    /// The clock is divided by so much.
    fn divided_by(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        self.pass(2);
        same(self.pass(3), wanted * 3, why)
    }

    /// The key, and then a value in CLKPS.
    fn divide(&mut self, value: u8) -> Result<(), String> {
        self.store(CLKPR, 0x80)?;
        self.store(CLKPR, value)
    }

    /// Sleep in this way, and wake up.
    fn nap(&mut self, control: u8) -> Result<Delay, String> {
        self.store(SMCR, control)?;
        self.block.sleep().ok_or("SLEEP does nothing")?;
        Ok(self.block.wake())
    }

    /// The two stores that set BODS.
    fn leave_the_supply(&mut self) -> Result<(), String> {
        self.store(MCUCR, 0x60)?;
        self.store(MCUCR, 0x40)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(OSCCAL, FACTORY, "the calibration")?;
    bench.reads(PRR, 0, "nothing is shut")?;
    bench.store(PRR, 0xEF)?;
    bench.store(OSCCAL, 0x5A)?;
    bench.store(SMCR, 0x0E)?;
    bench.reads(PRR, 0xEF, "all modules")?;
    bench.reads(OSCCAL, 0x5A, "another calibration")?;
    bench.reads(SMCR, 0x0E, "the way to sleep")?;
    bench.reads(CLKPR, 3, "divided by 8")?;
    bench.reads(MCUCR, 0, "nothing is set")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn source(wrong: Option<Wrong>) -> Result<(), String> {
    let table = [
        (8..=15, Source::Crystal),
        (6..=7, Source::FullSwing),
        (4..=5, Source::Watch),
        (3..=3, Source::Slow),
        (2..=2, Source::Calibrated),
        (0..=0, Source::External),
    ];
    for (choices, wanted) in table {
        for choice in choices {
            let found = Bench::with(wrong, low(0xF0 | choice)).block.source();
            same(found, Some(wanted), &format!("CKSEL at {choice}"))?;
        }
    }
    Ok(())
}

/// The choice: the chip has no clock.
fn source_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    same(
        Bench::with(wrong, low(0xF1)).block.source(),
        None,
        "CKSEL at 1",
    )
}

fn source_rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (fuses, hertz) in [
        (0x62, Some(8_000_000)),
        (0x63, Some(128_000)),
        (0x60, None),
        (0xFF, None),
    ] {
        same(
            Bench::with(wrong, low(fuses)).block.hertz(),
            hertz,
            &format!("the low byte {fuses:#x}"),
        )?;
    }
    Ok(())
}

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    same(
        Bench::with(wrong, low(0x62)).block.gives_the_clock(),
        false,
        "CKOUT is not programmed",
    )?;
    same(
        Bench::with(wrong, low(0x22)).block.gives_the_clock(),
        true,
        "it is",
    )
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for (fuses, cycles) in [
        (0xCE, 258),
        (0xEE, 1024),
        (0xCF, 1024),
        (0xFF, 16_384),
        (0xF6, 1024),
        (0xD7, 16_384),
        (0xE4, 1024),
        (0xE5, 32_768),
        (0xE3, 6),
        (0x62, 6),
        (0xE0, 6),
    ] {
        same(
            Bench::with(wrong, low(fuses)).block.start(),
            cycles,
            &format!("the low byte {fuses:#x}"),
        )?;
    }
    Ok(())
}

fn start_reset(wrong: Option<Wrong>) -> Result<(), String> {
    for (fuses, cycles, watchdog) in [
        (0xCE, 258 + 14, 512),
        (0xDE, 258 + 14, 8192),
        (0xEE, 1024 + 14, 0),
        (0xFF, 16_384 + 14, 8192),
        (0xC4, 1024 + 4, 0),
        (0xE5, 32_768 + 4, 8192),
        (0x62, 6 + 14, 8192),
        (0x53, 6 + 14, 512),
        (0xC0, 6 + 14, 0),
    ] {
        let wanted = Delay {
            cycles,
            watchdog,
            microseconds: 0,
        };
        same(
            Bench::with(wrong, low(fuses)).block.after_a_reset(),
            wanted,
            &format!("the low byte {fuses:#x}"),
        )?;
    }
    Ok(())
}

fn start_no_pin(wrong: Option<Wrong>) -> Result<(), String> {
    for (low, watchdog) in [
        (0xC2, 512),
        (0xC3, 512),
        (0xD2, 512),
        (0xE2, 8192),
        (0xC0, 0),
        (0xC4, 0),
        (0xEE, 0),
    ] {
        let fuses = Fuses {
            low,
            high: 0x59,
            extended: 0xFF,
        };
        let found = Bench::with(wrong, fuses).block.after_a_reset().watchdog;
        same(found, watchdog, &format!("the low byte {low:#x}"))?;
    }
    Ok(())
}

/// The choice: the longest one.
fn start_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    for fuses in [0xF0, 0xF2, 0xF3, 0xF4, 0xF5] {
        let found = Bench::with(wrong, low(fuses))
            .block
            .after_a_reset()
            .watchdog;
        same(found, 8192, &format!("the low byte {fuses:#x}"))?;
    }
    Ok(())
}

fn divide(wrong: Option<Wrong>) -> Result<(), String> {
    for value in 0..=8 {
        let mut bench = Bench::new(wrong);
        bench.divide(value)?;
        bench.divided_by(1 << value, &format!("CLKPS at {value}"))?;
    }
    Ok(())
}

/// The choice: the clock stays as it was.
fn divide_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    for value in 9..=15 {
        let mut bench = Bench::new(wrong);
        bench.divide(value)?;
        bench.reads(CLKPR, value, "it reads back")?;
        bench.divided_by(8, &format!("CLKPS at {value}"))?;
    }
    Ok(())
}

fn divide_first(wrong: Option<Wrong>) -> Result<(), String> {
    for (fuses, value, wanted) in [(0x62, 3, 8), (0xE2, 0, 1)] {
        let mut bench = Bench::with(wrong, low(fuses));
        bench.reads(CLKPR, value, "in the beginning")?;
        same(bench.pass(1), wanted, "the first cycle")?;
        bench.divide(5)?;
        bench.block.reset();
        bench.reads(CLKPR, value, "after a reset")?;
        same(bench.pass(1), wanted, "the first cycle after it")?;
    }
    Ok(())
}

fn divide_key(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for no_key in [0x00, 0x03, 0x81, 0xC0, 0x90] {
        bench.store(CLKPR, no_key)?;
        bench.store(CLKPR, 0x01)?;
        bench.reads(CLKPR, 3, &format!("after {no_key:#x}, which is no key"))?;
    }
    bench.divide(1)?;
    bench.reads(CLKPR, 1, "with the key")
}

fn divide_window(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (cycles, wanted) in [(0, 1), (3, 2), (4, 2), (9, 2)] {
        bench.store(CLKPR, 0x80)?;
        bench.pass(cycles);
        let before = bench.load(CLKPR)? & 0x80 != 0;
        same(before, cycles < 4, &format!("CLKPCE after {cycles} cycles"))?;
        bench.store(CLKPR, if cycles == 0 { 1 } else { 2 })?;
        bench.reads(CLKPR, wanted, &format!("a store after {cycles} cycles"))?;
        bench.store(CLKPR, 7)?;
        bench.reads(CLKPR, wanted, "and one more")?;
    }
    Ok(())
}

fn divide_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(CLKPR, 0x80)?;
    bench.pass(1);
    bench.store(CLKPR, 0x80)?;
    bench.pass(1);
    bench.reads(CLKPR, 0x83, "it does not end")?;
    bench.pass(1);
    bench.reads(CLKPR, 3, "nor does it last longer")
}

fn divide_switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let mut old = 8;
    for value in [0, 4, 1, 8, 2] {
        bench.divide(value)?;
        let new = 1 << value;
        let two = bench.pass(2);
        held((old + new..=old + 2 * new).contains(&two), || {
            format!("from {old} to {new} it takes {two}")
        })?;
        same(bench.pass(1), new, "then the new length holds")?;
        old = new;
    }
    Ok(())
}

/// The choice: as early as it can be.
fn divide_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.divide(4)?;
    same(bench.pass(1), 8, "one cycle of the old length")?;
    same(bench.pass(1), 16, "and one of the new")
}

/// The choice: nothing.
fn divide_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(CLKPR, 0x80)?;
    bench.store(CLKPR, 0x81)?;
    bench.reads(CLKPR, 0x83, "both")?;
    bench.store(CLKPR, 0x02)?;
    bench.reads(CLKPR, 0x02, "the store after it")
}

fn calibrate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(OSCCAL, FACTORY, "in the beginning")?;
    bench.store(OSCCAL, 0x31)?;
    bench.reads(OSCCAL, 0x31, "written")?;
    bench.block.reset();
    bench.reads(OSCCAL, FACTORY, "after a reset")
}

/// The choice: always the same.
fn calibrate_rate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for value in [0, 0x7F, 0x80, 0xFF] {
        bench.store(OSCCAL, value)?;
        same(
            bench.block.hertz(),
            Some(8_000_000),
            &format!("{value:#x} in OSCCAL"),
        )?;
    }
    Ok(())
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for control in [POWER_DOWN, IDLE] {
        bench.store(SMCR, control & !SLEEP_ENABLE)?;
        same(bench.block.sleep(), None, "SE is 0")?;
        same(bench.block.clock.asleep(), None, "the chip is awake")?;
        bench.store(SMCR, control)?;
        let mode = bench.block.sleep();
        held(mode.is_some() && bench.block.clock.asleep() == mode, || {
            format!("SE is 1: {mode:?}")
        })?;
        bench.block.wake();
    }
    Ok(())
}

fn sleep_modes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (control, mode) in [
        (IDLE, Mode::Idle),
        (NOISE_REDUCTION, Mode::NoiseReduction),
        (POWER_DOWN, Mode::PowerDown),
        (POWER_SAVE, Mode::PowerSave),
        (STANDBY, Mode::Standby),
        (EXTENDED_STANDBY, Mode::ExtendedStandby),
    ] {
        bench.store(SMCR, control)?;
        same(
            bench.block.sleep(),
            Some(mode),
            &format!("SMCR at {control:#x}"),
        )?;
    }
    Ok(())
}

/// The choice: nothing.
fn sleep_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for control in [0b1001, 0b1011] {
        bench.store(SMCR, control)?;
        same(bench.block.sleep(), None, &format!("SMCR at {control:#x}"))?;
    }
    Ok(())
}

/// The choice: with every source.
fn sleep_standby(wrong: Option<Wrong>) -> Result<(), String> {
    for fuses in [0xFF, 0xF6, 0xE5, 0x62, 0xE3, 0xE0] {
        let mut bench = Bench::with(wrong, low(fuses));
        for (control, mode) in [
            (STANDBY, Mode::Standby),
            (EXTENDED_STANDBY, Mode::ExtendedStandby),
        ] {
            bench.store(SMCR, control)?;
            same(
                bench.block.sleep(),
                Some(mode),
                &format!("the low byte {fuses:#x}"),
            )?;
        }
    }
    Ok(())
}

fn running(wrong: Option<Wrong>) -> Result<(), String> {
    let bench = Bench::new(wrong);
    for (mode, devices, converter) in [
        (Mode::Idle, true, true),
        (Mode::NoiseReduction, false, true),
        (Mode::PowerDown, false, false),
        (Mode::PowerSave, false, false),
        (Mode::Standby, false, false),
        (Mode::ExtendedStandby, false, false),
    ] {
        for is_apart in [false, true] {
            let running = bench.block.running(mode, is_apart);
            same(
                (running.devices, running.converter),
                (devices, converter),
                &format!("{mode:?}"),
            )?;
        }
    }
    Ok(())
}

fn running_source(wrong: Option<Wrong>) -> Result<(), String> {
    let bench = Bench::new(wrong);
    for (mode, chips, own) in [
        (Mode::Idle, true, true),
        (Mode::NoiseReduction, true, true),
        (Mode::PowerDown, false, false),
        (Mode::PowerSave, true, false),
        (Mode::Standby, true, true),
        (Mode::ExtendedStandby, true, true),
    ] {
        let found = [false, true].map(|is_apart| bench.block.running(mode, is_apart).source);
        same(found, [chips, own], &format!("{mode:?}"))?;
    }
    Ok(())
}

fn running_timer2(wrong: Option<Wrong>) -> Result<(), String> {
    let bench = Bench::new(wrong);
    for (mode, chips, own) in [
        (Mode::Idle, true, true),
        (Mode::NoiseReduction, false, true),
        (Mode::PowerDown, false, false),
        (Mode::PowerSave, true, true),
        (Mode::Standby, false, false),
    ] {
        let found = [false, true].map(|is_apart| bench.block.running(mode, is_apart).timer2);
        same(found, [chips, own], &format!("{mode:?}"))?;
    }
    same(
        bench.block.running(Mode::ExtendedStandby, true).timer2,
        true,
        "extended standby",
    )
}

/// The choice: as in power-save.
fn sleep_timer2(wrong: Option<Wrong>) -> Result<(), String> {
    let bench = Bench::new(wrong);
    same(
        bench.block.running(Mode::ExtendedStandby, false).timer2,
        true,
        "with the clock of the chip",
    )
}

fn wake(wrong: Option<Wrong>) -> Result<(), String> {
    use Cause::{Address, Converter, Memory, Other, Pins, Timer2, Watchdog};
    let bench = Bench::new(wrong);
    let rows: [(Mode, &[Cause]); 6] = [
        (
            Mode::Idle,
            &[Pins, Address, Timer2, Memory, Converter, Watchdog, Other],
        ),
        (
            Mode::NoiseReduction,
            &[Pins, Address, Timer2, Memory, Converter, Watchdog],
        ),
        (Mode::PowerDown, &[Pins, Address, Watchdog]),
        (Mode::PowerSave, &[Pins, Address, Timer2, Watchdog]),
        (Mode::Standby, &[Pins, Address, Watchdog]),
        (Mode::ExtendedStandby, &[Pins, Address, Timer2, Watchdog]),
    ];
    for (mode, causes) in rows {
        for cause in [Pins, Address, Timer2, Memory, Converter, Watchdog, Other] {
            let found = bench.block.ends(mode, cause, true);
            same(
                found,
                causes.contains(&cause),
                &format!("{mode:?} and {cause:?}"),
            )?;
        }
    }
    same(
        bench.block.ends(Mode::NoiseReduction, Timer2, false),
        false,
        "timer 2 stands still",
    )
}

fn wake_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (fuses, cycles) in [(0xFF, 16_384), (0x62, 6), (0xE5, 32_768)] {
        let mut bench = Bench::with(wrong, low(fuses));
        for control in [POWER_DOWN, POWER_SAVE] {
            same(
                bench.nap(control)?.cycles,
                cycles,
                &format!("the low byte {fuses:#x}"),
            )?;
        }
        for control in [STANDBY, EXTENDED_STANDBY] {
            same(bench.nap(control)?.cycles, 6, "the source runs on")?;
        }
        same(bench.block.clock.asleep(), None, "awake")?;
    }
    Ok(())
}

/// The choice: none.
fn wake_shallow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, low(0xFF));
    for control in [IDLE, NOISE_REDUCTION] {
        same(
            bench.nap(control)?,
            Delay::default(),
            &format!("SMCR at {control:#x}"),
        )?;
    }
    Ok(())
}

fn supply_key(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, WATCHED);
    let mut is_watched = |stores: &[u8], cycles| {
        bench.pass(9);
        bench.store(SMCR, POWER_DOWN)?;
        for (index, value) in stores.iter().enumerate() {
            bench.pass(if index == 0 { 0 } else { cycles });
            bench.store(MCUCR, *value)?;
        }
        bench.block.sleep();
        let is_watched = bench.block.clock.watches_the_supply();
        bench.block.wake();
        Ok::<_, String>(is_watched)
    };
    same(is_watched(&[0x40], 0)?, true, "BODS alone")?;
    same(is_watched(&[0x60], 0)?, true, "the first store alone")?;
    same(is_watched(&[0x20, 0x40], 0)?, true, "BODSE alone first")?;
    same(is_watched(&[0x60, 0x00], 0)?, true, "BODS at 0")?;
    same(is_watched(&[0x60, 0x40], 0)?, false, "both")?;
    same(is_watched(&[0x60, 0x40], 3)?, false, "in the fourth cycle")?;
    same(is_watched(&[0x60, 0x40], 4)?, true, "in the fifth")
}

fn supply_active(wrong: Option<Wrong>) -> Result<(), String> {
    for (cycles, is_watched) in [(0, false), (2, false), (3, true), (20, true)] {
        let mut bench = Bench::with(wrong, WATCHED);
        bench.store(SMCR, POWER_DOWN)?;
        bench.leave_the_supply()?;
        bench.pass(cycles);
        bench.block.sleep();
        same(
            bench.block.clock.watches_the_supply(),
            is_watched,
            &format!("SLEEP after {cycles} cycles"),
        )?;
    }
    Ok(())
}

fn supply_sleep(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, is_watched) in [
        (IDLE, true),
        (NOISE_REDUCTION, true),
        (POWER_DOWN, false),
        (POWER_SAVE, false),
        (STANDBY, false),
        (EXTENDED_STANDBY, false),
    ] {
        let mut bench = Bench::with(wrong, WATCHED);
        bench.store(SMCR, control)?;
        bench.leave_the_supply()?;
        same(bench.block.clock.watches_the_supply(), true, "awake")?;
        bench.block.sleep();
        same(
            bench.block.clock.watches_the_supply(),
            is_watched,
            &format!("SMCR at {control:#x}"),
        )?;
        bench.block.wake();
        same(bench.block.clock.watches_the_supply(), true, "awake again")?;
    }
    Ok(())
}

fn supply_wake(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, WATCHED);
    same(
        bench.nap(POWER_DOWN)?.microseconds,
        0,
        "the supply is watched",
    )?;
    bench.leave_the_supply()?;
    let delay = bench.nap(POWER_DOWN)?;
    same((delay.cycles, delay.microseconds), (6, 60), "it is not")?;
    // Without the fuses nothing watches the supply, so nothing has to come back.
    let mut bench = Bench::new(wrong);
    bench.leave_the_supply()?;
    same(bench.nap(POWER_DOWN)?.microseconds, 0, "it never is")
}

/// The choice: as long as each has an effect.
fn supply_reads(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, WATCHED);
    bench.store(MCUCR, 0x60)?;
    bench.reads(MCUCR, 0x20, "the first store")?;
    bench.pass(3);
    bench.reads(MCUCR, 0x20, "the fourth cycle")?;
    bench.store(MCUCR, 0x40)?;
    bench.reads(MCUCR, 0x40, "the second store")?;
    bench.pass(2);
    bench.reads(MCUCR, 0x40, "the third cycle")?;
    bench.pass(1);
    bench.reads(MCUCR, 0, "over")?;
    bench.store(MCUCR, 0x60)?;
    bench.pass(4);
    bench.reads(MCUCR, 0, "the first store alone")
}

fn vectors(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for value in [VECTORS_MOVED, 0] {
        bench.store(MCUCR, VECTORS_KEY)?;
        bench.store(MCUCR, value)?;
        same(
            bench.block.moves_the_vectors(),
            value != 0,
            &format!("{value:#x} in MCUCR"),
        )?;
    }
    Ok(())
}

fn vectors_key(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(MCUCR, VECTORS_MOVED)?;
    bench.reads(MCUCR, 0, "without the key")?;
    bench.store(MCUCR, VECTORS_KEY | VECTORS_MOVED)?;
    bench.reads(MCUCR, VECTORS_KEY, "the key alone")?;
    bench.pass(3);
    bench.store(MCUCR, VECTORS_MOVED)?;
    bench.reads(MCUCR, VECTORS_MOVED, "in the fourth cycle")?;
    bench.store(MCUCR, 0)?;
    bench.reads(MCUCR, VECTORS_MOVED, "the key is gone")?;
    bench.store(MCUCR, VECTORS_KEY)?;
    bench.pass(4);
    bench.store(MCUCR, 0)?;
    bench.reads(MCUCR, VECTORS_MOVED, "in the fifth")
}

fn vectors_hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.holds_interrupts(), false, "in the beginning")?;
    bench.store(MCUCR, VECTORS_KEY)?;
    for cycle in 1..=4 {
        same(
            bench.block.holds_interrupts(),
            true,
            &format!("cycle {cycle}"),
        )?;
        bench.pass(1);
    }
    same(
        bench.block.holds_interrupts(),
        false,
        "the four cycles are over",
    )?;
    bench.store(MCUCR, VECTORS_KEY)?;
    bench.store(MCUCR, VECTORS_MOVED)?;
    same(
        bench.block.holds_interrupts(),
        true,
        "before the next instruction",
    )?;
    bench.pass(1);
    same(bench.block.holds_interrupts(), false, "after it")
}

/// The choice: it does.
fn vectors_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(MCUCR, VECTORS_KEY)?;
    bench.pass(2);
    bench.store(MCUCR, VECTORS_KEY)?;
    bench.pass(3);
    bench.store(MCUCR, VECTORS_MOVED)?;
    bench.reads(MCUCR, VECTORS_MOVED, "seven cycles after the first one")
}

fn pull_ups(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for value in [
        PULL_UPS_OFF,
        0,
        PULL_UPS_OFF | VECTORS_KEY,
        PULL_UPS_OFF | VECTORS_MOVED,
    ] {
        bench.store(MCUCR, value)?;
        let wanted = value & PULL_UPS_OFF != 0;
        same(
            bench.block.clock.turns_pull_ups_off(),
            wanted,
            &format!("{value:#x} in MCUCR"),
        )?;
    }
    Ok(())
}

fn shut(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.shut(false), 0, "in the beginning")?;
    for bit in [0, 1, 2, 3, 5, 6, 7] {
        bench.store(PRR, 1 << bit)?;
        same(bench.block.shut(false), 1 << bit, &format!("bit {bit}"))?;
    }
    Ok(())
}

fn shut_timer2(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(PRR, 0xFF)?;
    same(
        (bench.block.shut(false), bench.block.shut(true)),
        (0xEF, 0xAF),
        "all modules",
    )
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, WATCHED);
    bench.store(MCUCR, 0x71)?;
    bench.store(PRR, 0xFF)?;
    bench.store(SMCR, POWER_SAVE)?;
    bench.block.sleep();
    bench.block.reset();
    same(bench.block.clock.asleep(), None, "awake")?;
    for at in [SMCR, MCUCR, PRR] {
        bench.reads(at, 0, "after a reset")?;
    }
    same(
        bench.block.holds_interrupts(),
        false,
        "nothing holds the interrupts",
    )
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-clock-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
