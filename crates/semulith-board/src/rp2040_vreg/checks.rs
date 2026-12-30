//! The contract checks of the supply and the reset of the chip, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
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
        id: "CHK-VREG-MAP-POS",
        obligation: "OB-VREG-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-VREG-MAP-NEG",
        obligation: "OB-VREG-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-VREG-ALIAS-POS",
        obligation: "OB-VREG-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-VREG-ALIAS-NEG",
        obligation: "OB-VREG-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-VREG-ALIAS-READ-POS",
        obligation: "OB-VREG-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-VREG-ALIAS-READ-NEG",
        obligation: "OB-VREG-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-VREG-NARROW-WRITE-POS",
        obligation: "OB-VREG-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-VREG-NARROW-WRITE-NEG",
        obligation: "OB-VREG-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-VREG-NARROW-READ-POS",
        obligation: "OB-VREG-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-VREG-NARROW-READ-NEG",
        obligation: "OB-VREG-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-VREG-ACCESS-OTHER-POS",
        obligation: "OB-VREG-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-VREG-ACCESS-OTHER-NEG",
        obligation: "OB-VREG-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-VREG-RESERVED-POS",
        obligation: "OB-VREG-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-VREG-RESERVED-NEG",
        obligation: "OB-VREG-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-VREG-RESERVED-BITS-POS",
        obligation: "OB-VREG-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-VREG-RESERVED-BITS-NEG",
        obligation: "OB-VREG-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-VREG-READ-ONLY-POS",
        obligation: "OB-VREG-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-VREG-READ-ONLY-NEG",
        obligation: "OB-VREG-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-VREG-RESET-POS",
        obligation: "OB-VREG-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-VREG-RESET-NEG",
        obligation: "OB-VREG-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsAtLowPower),
    },
    ContractCheck {
        id: "CHK-VREG-VOLTAGE-POS",
        obligation: "OB-VREG-VOLTAGE",
        evidence: Evidence::Keeps(voltage),
    },
    ContractCheck {
        id: "CHK-VREG-VOLTAGE-NEG",
        obligation: "OB-VREG-VOLTAGE",
        evidence: Evidence::Refuses(voltage, Wrong::VoltageOfTheNextCode),
    },
    ContractCheck {
        id: "CHK-VREG-MODE-POS",
        obligation: "OB-VREG-MODE",
        evidence: Evidence::Keeps(mode),
    },
    ContractCheck {
        id: "CHK-VREG-MODE-NEG",
        obligation: "OB-VREG-MODE",
        evidence: Evidence::Refuses(mode, Wrong::ModesExchanged),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-RISES-POS",
        obligation: "OB-VREG-ROK-RISES",
        evidence: Evidence::Keeps(rok_rises),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-RISES-NEG",
        obligation: "OB-VREG-ROK-RISES",
        evidence: Evidence::Refuses(rok_rises, Wrong::RokAtEighty),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-FALLS-POS",
        obligation: "OB-VREG-ROK-FALLS",
        evidence: Evidence::Keeps(rok_falls),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-FALLS-NEG",
        obligation: "OB-VREG-ROK-FALLS",
        evidence: Evidence::Refuses(rok_falls, Wrong::RokFallsAtNinety),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-RAISED-POS",
        obligation: "OB-VREG-ROK-RAISED",
        evidence: Evidence::Keeps(rok_raised),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-RAISED-NEG",
        obligation: "OB-VREG-ROK-RAISED",
        evidence: Evidence::Refuses(rok_raised, Wrong::RaisedKeepsRok),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-RELEASED-POS",
        obligation: "OB-VREG-ROK-RELEASED",
        evidence: Evidence::Keeps(rok_released),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-RELEASED-NEG",
        obligation: "OB-VREG-ROK-RELEASED",
        evidence: Evidence::Refuses(rok_released, Wrong::ReleasedKeepsRok),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-SHUT-POS",
        obligation: "OB-VREG-ROK-SHUT",
        evidence: Evidence::Keeps(rok_shut),
    },
    ContractCheck {
        id: "CHK-VREG-ROK-SHUT-NEG",
        obligation: "OB-VREG-ROK-SHUT",
        evidence: Evidence::Refuses(rok_shut, Wrong::ShutKeepsRok),
    },
    ContractCheck {
        id: "CHK-VREG-POWER-POS",
        obligation: "OB-VREG-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-VREG-POWER-NEG",
        obligation: "OB-VREG-POWER",
        evidence: Evidence::Refuses(power, Wrong::StartsAtAnyVoltage),
    },
    ContractCheck {
        id: "CHK-VREG-POWER-STAYS-POS",
        obligation: "OB-VREG-POWER-STAYS",
        evidence: Evidence::Keeps(power_stays),
    },
    ContractCheck {
        id: "CHK-VREG-POWER-STAYS-NEG",
        obligation: "OB-VREG-POWER-STAYS",
        evidence: Evidence::Refuses(power_stays, Wrong::FallsWithThePower),
    },
    ContractCheck {
        id: "CHK-VREG-BROWN-OUT-POS",
        obligation: "OB-VREG-BROWN-OUT",
        evidence: Evidence::Keeps(brown_out),
    },
    ContractCheck {
        id: "CHK-VREG-BROWN-OUT-NEG",
        obligation: "OB-VREG-BROWN-OUT",
        evidence: Evidence::Refuses(brown_out, Wrong::NoBrownOut),
    },
    ContractCheck {
        id: "CHK-VREG-BROWN-SHORT-POS",
        obligation: "OB-VREG-BROWN-SHORT",
        evidence: Evidence::Keeps(brown_short),
    },
    ContractCheck {
        id: "CHK-VREG-BROWN-SHORT-NEG",
        obligation: "OB-VREG-BROWN-SHORT",
        evidence: Evidence::Refuses(brown_short, Wrong::ShortOnesCount),
    },
    ContractCheck {
        id: "CHK-VREG-ACTIVE-POS",
        obligation: "OB-VREG-ACTIVE",
        evidence: Evidence::Keeps(active),
    },
    ContractCheck {
        id: "CHK-VREG-ACTIVE-NEG",
        obligation: "OB-VREG-ACTIVE",
        evidence: Evidence::Refuses(active, Wrong::ActiveAtOnce),
    },
    ContractCheck {
        id: "CHK-VREG-DISABLED-POS",
        obligation: "OB-VREG-DISABLED",
        evidence: Evidence::Keeps(disabled),
    },
    ContractCheck {
        id: "CHK-VREG-DISABLED-NEG",
        obligation: "OB-VREG-DISABLED",
        evidence: Evidence::Refuses(disabled, Wrong::DetectsAlways),
    },
    ContractCheck {
        id: "CHK-VREG-ENABLED-AGAIN-POS",
        obligation: "OB-VREG-ENABLED-AGAIN",
        evidence: Evidence::Keeps(enabled_again),
    },
    ContractCheck {
        id: "CHK-VREG-ENABLED-AGAIN-NEG",
        obligation: "OB-VREG-ENABLED-AGAIN",
        evidence: Evidence::Refuses(enabled_again, Wrong::EnabledAtOnce),
    },
    ContractCheck {
        id: "CHK-VREG-BOD-RESET-POS",
        obligation: "OB-VREG-BOD-RESET",
        evidence: Evidence::Keeps(bod_reset),
    },
    ContractCheck {
        id: "CHK-VREG-BOD-RESET-NEG",
        obligation: "OB-VREG-BOD-RESET",
        evidence: Evidence::Refuses(bod_reset, Wrong::ResetIsActiveAtOnce),
    },
    ContractCheck {
        id: "CHK-VREG-THRESHOLD-POS",
        obligation: "OB-VREG-THRESHOLD",
        evidence: Evidence::Keeps(threshold),
    },
    ContractCheck {
        id: "CHK-VREG-THRESHOLD-NEG",
        obligation: "OB-VREG-THRESHOLD",
        evidence: Evidence::Refuses(threshold, Wrong::ThresholdOfTheNextCode),
    },
    ContractCheck {
        id: "CHK-VREG-PROGRAM-POS",
        obligation: "OB-VREG-PROGRAM",
        evidence: Evidence::Keeps(program),
    },
    ContractCheck {
        id: "CHK-VREG-PROGRAM-NEG",
        obligation: "OB-VREG-PROGRAM",
        evidence: Evidence::Refuses(program, Wrong::ProgrammedAtOnce),
    },
    ContractCheck {
        id: "CHK-VREG-CHANGE-AGAIN-POS",
        obligation: "OB-VREG-CHANGE-AGAIN",
        evidence: Evidence::Keeps(change_again),
    },
    ContractCheck {
        id: "CHK-VREG-CHANGE-AGAIN-NEG",
        obligation: "OB-VREG-CHANGE-AGAIN",
        evidence: Evidence::Refuses(change_again, Wrong::FirstChangeCounts),
    },
    ContractCheck {
        id: "CHK-VREG-DELAYS-POS",
        obligation: "OB-VREG-DELAYS",
        evidence: Evidence::Keeps(delays),
    },
    ContractCheck {
        id: "CHK-VREG-DELAYS-NEG",
        obligation: "OB-VREG-DELAYS",
        evidence: Evidence::Refuses(delays, Wrong::DelaysAreTheGreatest),
    },
    ContractCheck {
        id: "CHK-VREG-THRESHOLDS-POS",
        obligation: "OB-VREG-THRESHOLDS",
        evidence: Evidence::Keeps(thresholds),
    },
    ContractCheck {
        id: "CHK-VREG-THRESHOLDS-NEG",
        obligation: "OB-VREG-THRESHOLDS",
        evidence: Evidence::Refuses(thresholds, Wrong::ThresholdIsTheGreatest),
    },
    ContractCheck {
        id: "CHK-VREG-SHUTDOWN-POS",
        obligation: "OB-VREG-SHUTDOWN",
        evidence: Evidence::Keeps(shutdown),
    },
    ContractCheck {
        id: "CHK-VREG-SHUTDOWN-NEG",
        obligation: "OB-VREG-SHUTDOWN",
        evidence: Evidence::Refuses(shutdown, Wrong::StaysShut),
    },
    ContractCheck {
        id: "CHK-VREG-SHUTDOWN-LASTS-POS",
        obligation: "OB-VREG-SHUTDOWN-LASTS",
        evidence: Evidence::Keeps(shutdown_lasts),
    },
    ContractCheck {
        id: "CHK-VREG-SHUTDOWN-LASTS-NEG",
        obligation: "OB-VREG-SHUTDOWN-LASTS",
        evidence: Evidence::Refuses(shutdown_lasts, Wrong::ShutdownEnds),
    },
    ContractCheck {
        id: "CHK-VREG-PIN-POS",
        obligation: "OB-VREG-PIN",
        evidence: Evidence::Keeps(pin),
    },
    ContractCheck {
        id: "CHK-VREG-PIN-NEG",
        obligation: "OB-VREG-PIN",
        evidence: Evidence::Refuses(pin, Wrong::RunIsIgnored),
    },
    ContractCheck {
        id: "CHK-VREG-PIN-HIGH-POS",
        obligation: "OB-VREG-PIN-HIGH",
        evidence: Evidence::Keeps(pin_high),
    },
    ContractCheck {
        id: "CHK-VREG-PIN-HIGH-NEG",
        obligation: "OB-VREG-PIN-HIGH",
        evidence: Evidence::Refuses(pin_high, Wrong::RunIsEnough),
    },
    ContractCheck {
        id: "CHK-VREG-RESCUE-POS",
        obligation: "OB-VREG-RESCUE",
        evidence: Evidence::Keeps(rescue),
    },
    ContractCheck {
        id: "CHK-VREG-RESCUE-NEG",
        obligation: "OB-VREG-RESCUE",
        evidence: Evidence::Refuses(rescue, Wrong::RescueSetsNoFlag),
    },
    ContractCheck {
        id: "CHK-VREG-REASON-POS",
        obligation: "OB-VREG-REASON",
        evidence: Evidence::Keeps(reason),
    },
    ContractCheck {
        id: "CHK-VREG-REASON-NEG",
        obligation: "OB-VREG-REASON",
        evidence: Evidence::Refuses(reason, Wrong::ReasonsAdd),
    },
    ContractCheck {
        id: "CHK-VREG-REASON-BOTH-POS",
        obligation: "OB-VREG-REASON-BOTH",
        evidence: Evidence::Keeps(reason_both),
    },
    ContractCheck {
        id: "CHK-VREG-REASON-BOTH-NEG",
        obligation: "OB-VREG-REASON-BOTH",
        evidence: Evidence::Refuses(reason_both, Wrong::LastReasonCounts),
    },
    ContractCheck {
        id: "CHK-VREG-FLAG-CLEAR-POS",
        obligation: "OB-VREG-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-VREG-FLAG-CLEAR-NEG",
        obligation: "OB-VREG-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::FlagStays),
    },
    ContractCheck {
        id: "CHK-VREG-FLAG-RUN-POS",
        obligation: "OB-VREG-FLAG-RUN",
        evidence: Evidence::Keeps(flag_run),
    },
    ContractCheck {
        id: "CHK-VREG-FLAG-RUN-NEG",
        obligation: "OB-VREG-FLAG-RUN",
        evidence: Evidence::Refuses(flag_run, Wrong::RunKeepsTheFlag),
    },
    ContractCheck {
        id: "CHK-VREG-AGAIN-POS",
        obligation: "OB-VREG-AGAIN",
        evidence: Evidence::Keeps(again),
    },
    ContractCheck {
        id: "CHK-VREG-AGAIN-NEG",
        obligation: "OB-VREG-AGAIN",
        evidence: Evidence::Refuses(again, Wrong::RestartClearsTheReason),
    },
];

impl Port {
    /// A chip that has just started from its supply.
    fn ready(wrong: Option<Wrong>) -> Self {
        let mut port = Self::started(wrong);
        port.volt(1100);
        port.lasts(10_010);
        port
    }

    /// The core hangs on the regulator, and both have so many millivolts now.
    fn volt(&mut self, millivolts: u32) {
        self.block.set_core(millivolts);
        self.block.set_output(millivolts);
    }

    fn lasts(&mut self, nanoseconds: u64) {
        self.block.advance(nanoseconds);
    }

    fn is_held(&self, wanted: bool, why: &str) -> Result<(), String> {
        let is_held = self.block.is_held();
        held(is_held == wanted, || {
            format!(
                "{why}: the chip is {}held in reset",
                if is_held { "" } else { "not " }
            )
        })
    }

    fn is_regulated(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let word = self.load(VREG, semulith_core::env::AccessWidth::W).unwrap() as u32;
        held((word & ROK != 0) == wanted, || {
            format!("{why}: VREG is {word:#x}")
        })
    }

    /// A voltage for a while, and whether the chip is held in reset after it.
    fn after(&mut self, millivolts: u32, nanoseconds: u64) -> bool {
        self.volt(millivolts);
        self.lasts(nanoseconds);
        self.block.is_held()
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(0x0, 0xC1)?;
    port.writes(0x4, 0xA0)?;
    port.reads(0x0, 0x10C1, "the regulator")?;
    port.reads(0x4, 0xA0, "the detection")?;
    port.reads(0x8, 0x100, "the reason")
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

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.reads(VREG, 0x10B1, "after a power-up")?;
    port.reads(BOD, 0x91, "after a power-up")?;
    port.reads(CHIP_RESET, 0x100, "after a power-up")
}

fn voltage(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    for (code, wanted) in [
        (0, 800),
        (5, 800),
        (6, 850),
        (10, 1050),
        (11, 1100),
        (15, 1300),
    ] {
        port.writes(VREG, code << 4 | 1)?;
        let output = port.block.output();
        held(output == Output::Regulated(wanted), || {
            format!("code {code} gives {output:?}")
        })?;
    }
    Ok(())
}

fn mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    let modes = [
        (0xB1, Output::Regulated(1100)),
        (0xB3, Output::Released),
        (0xB0, Output::Grounded),
        (0xB2, Output::Grounded),
    ];
    for (data, wanted) in modes {
        port.writes(VREG, data)?;
        let output = port.block.output();
        held(output == wanted, || format!("{data:#x} gives {output:?}"))?;
    }
    Ok(())
}

fn rok_rises(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (millivolts, wanted) in [(0, false), (989, false), (990, true), (1100, true)] {
        port.block.set_output(millivolts);
        port.is_regulated(wanted, "a voltage that rises")?;
    }
    Ok(())
}

fn rok_falls(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    for (millivolts, wanted) in [
        (989, true),
        (957, true),
        (956, false),
        (989, false),
        (990, true),
    ] {
        port.block.set_output(millivolts);
        port.is_regulated(wanted, "a voltage that falls")?;
    }
    Ok(())
}

fn rok_raised(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(VREG, 0xF1)?;
    port.is_regulated(false, "1.3 V are selected")?;
    port.block.set_output(1169);
    port.is_regulated(false, "less than 90%")?;
    port.block.set_output(1170);
    port.is_regulated(true, "90%")
}

fn rok_released(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(VREG, 0xB3)?;
    port.is_regulated(false, "the pin is let go")
}

/// The choice: at once.
fn rok_shut(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(VREG, 0xB0)?;
    port.is_regulated(false, "the regulator is shut down")
}

fn power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(port.after(957, 1_000_000), || "0.957 V are enough".into())?;
    // two that are too short, with a break between them
    held(port.after(1100, 2_000), || "2 µs are enough".into())?;
    held(port.after(900, 10), || "it starts at 0.9 V".into())?;
    held(port.after(1100, 2_000), || {
        "2 µs are enough after others".into()
    })?;
    held(!port.after(1100, 10_000), || "it never starts".into())
}

fn power_stays(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(BOD, 0x90)?;
    held(!port.after(500, 1_000_000), || {
        "0.5 V reset the chip without a detection".into()
    })
}

fn brown_out(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.writes(VREG, 0xC1)?;
    held(port.after(850, 10_100), || {
        "0.85 V do not reset the chip".into()
    })?;
    held(!port.after(1100, 10_100), || {
        "it does not start again".into()
    })?;
    port.reads(CHIP_RESET, 0x100, "the reason")?;
    port.reads(VREG, 0x10B1, "the regulator")
}

fn brown_short(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    for _ in 0..5 {
        held(!port.after(700, 2_000), || "2 µs are enough".into())?;
        held(!port.after(1100, 10), || "it is held at 1.1 V".into())?;
    }
    Ok(())
}

fn active(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volt(1100);
    port.lasts(3_001);
    held(!port.after(700, 40_000), || {
        "the detection is active too soon".into()
    })?;
    held(port.after(700, 60_000), || "it never is".into())
}

fn disabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.writes(BOD, 0x90)?;
    held(!port.after(700, 1_000_000), || {
        "it is off, and has reset the chip".into()
    })
}

fn enabled_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.writes(BOD, 0x90)?;
    port.volt(700);
    port.writes(BOD, 0x91)?;
    port.lasts(20_000);
    port.is_held(false, "20 µs after it was switched on")?;
    port.lasts(20_000);
    port.is_held(true, "40 µs after")
}

fn bod_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.volt(700);
    port.block.reset();
    port.lasts(20_000);
    port.is_held(false, "20 µs after the reset of its register")?;
    port.lasts(20_000);
    port.is_held(true, "40 µs after")
}

fn threshold(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, wanted) in [(0, 473), (6, 731), (9, 860), (12, 989), (15, 1118)] {
        let mut port = Port::ready(wrong);
        port.volt(1200);
        port.lasts(200_000);
        // a change, so that the code counts anew
        port.writes(BOD, 0x31)?;
        port.lasts(50_000);
        port.writes(BOD, code << 4 | 1)?;
        port.lasts(50_000);
        held(!port.after(wanted, 20_000), || {
            format!("code {code} resets at {wanted} mV")
        })?;
        // above 0.957 V the chip starts again soon after
        held(port.after(wanted - 1, 4_000), || {
            format!("code {code} does not reset below {wanted} mV")
        })?;
    }
    Ok(())
}

fn program(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.volt(900);
    port.writes(BOD, 0xF1)?;
    port.lasts(15_000);
    port.is_held(false, "15 µs after the change")?;
    port.lasts(20_000);
    port.is_held(true, "35 µs after")
}

/// The choice: the delay begins anew.
fn change_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.volt(900);
    port.writes(BOD, 0xE1)?;
    port.lasts(15_000);
    port.writes(BOD, 0xF1)?;
    port.lasts(15_000);
    port.is_held(false, "15 µs after the second change")?;
    port.lasts(20_000);
    port.is_held(true, "35 µs after")
}

/// The choice: their typical length.
fn delays(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(port.after(1100, 3_000), || {
        "the power-up is too short".into()
    })?;
    held(!port.after(1100, 1), || "it is too long".into())?;
    held(!port.after(700, 58_000), || {
        "the activation is too short".into()
    })?;
    held(port.after(700, 1), || "it is too long".into())
}

/// The choice: their nominal value.
fn thresholds(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(port.after(957, 100_000), || "0.957 V start the chip".into())?;
    held(!port.after(958, 100_000), || "0.958 V do not".into())
}

/// A regulator that supplies the core: after a write, let so much time pass in steps of 100 ns.
fn follows(port: &mut Port, nanoseconds: u64) {
    for _ in 0..nanoseconds / 100 {
        match port.block.output() {
            Output::Regulated(millivolts) => port.volt(millivolts),
            Output::Released => {}
            Output::Grounded => port.volt(0),
        }
        port.lasts(100);
    }
}

fn shutdown(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    follows(&mut port, 200_000);
    port.writes(VREG, 0xB0)?;
    follows(&mut port, 5_000);
    port.is_held(true, "it is shut down")?;
    follows(&mut port, 20_000);
    port.is_held(false, "the regulator is on again")?;
    port.reads(VREG, 0x10B1, "the regulator")
}

fn shutdown_lasts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    follows(&mut port, 200_000);
    port.writes(BOD, 0x90)?;
    port.writes(VREG, 0xB0)?;
    follows(&mut port, 5_000_000);
    let output = port.block.output();
    held(output == Output::Grounded, || {
        format!("after 5 ms the regulator gives {output:?}")
    })
}

fn pin(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.lasts(200_000);
    port.writes(VREG, 0xC1)?;
    port.block.set_run(false);
    port.is_held(true, "RUN is low")?;
    port.lasts(1_000_000);
    port.is_held(true, "RUN is still low")?;
    port.reads(VREG, 0x10B1, "the regulator")
}

fn pin_high(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_run(false);
    port.block.set_run(true);
    port.is_held(true, "RUN is high, and there is no supply")?;
    port.volt(1100);
    port.lasts(20_000);
    port.block.set_run(false);
    port.block.set_run(true);
    port.is_held(false, "RUN is high")
}

fn rescue(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.block.set_rescue(true);
    port.is_held(true, "the debugger holds the chip")?;
    port.block.set_rescue(false);
    port.is_held(false, "it has let go")?;
    port.reads(CHIP_RESET, 0x110_0000, "the reason and the flag")
}

fn reason(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.reads(CHIP_RESET, 1 << 8, "the supply")?;
    port.block.set_run(false);
    port.block.set_run(true);
    port.reads(CHIP_RESET, 1 << 16, "the pin")?;
    port.block.set_rescue(true);
    port.block.set_rescue(false);
    port.writes(CHIP_RESET, 1 << 24)?;
    port.reads(CHIP_RESET, 1 << 20, "the debugger")
}

/// The choice: the supply before the pin, and the pin before the debugger.
fn reason_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.set_run(false);
    port.volt(1100);
    port.lasts(20_000);
    port.is_held(true, "RUN is low")?;
    port.block.set_run(true);
    port.reads(
        CHIP_RESET,
        1 << 8,
        "a pin that is low while the supply comes up",
    )?;
    port.block.set_run(false);
    port.block.set_rescue(true);
    port.block.set_run(true);
    port.is_held(true, "the debugger holds the chip")?;
    port.block.set_rescue(false);
    port.reads(CHIP_RESET, 1 << 16, "the pin and the debugger")
}

fn flag_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.block.set_rescue(true);
    port.block.set_rescue(false);
    port.writes(CHIP_RESET, !(1 << 24))?;
    port.reads(CHIP_RESET, 0x110_0000, "a 0 is written to the flag")?;
    port.writes(CHIP_RESET, 1 << 24)?;
    port.reads(CHIP_RESET, 0x10_0000, "a 1 is written")
}

/// The choice: it does.
fn flag_run(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.block.set_rescue(true);
    port.block.set_rescue(false);
    port.block.set_run(false);
    port.block.set_run(true);
    port.reads(
        CHIP_RESET,
        1 << 16,
        "a reset by the pin after one by the debugger",
    )
}

fn again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(VREG, 0xC1)?;
    port.writes(BOD, 0xA0)?;
    port.block.reset();
    port.reads(VREG, 0x10B1, "the regulator")?;
    port.reads(BOD, 0x91, "the detection")?;
    port.reads(CHIP_RESET, 0x100, "the reason")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-vreg-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
