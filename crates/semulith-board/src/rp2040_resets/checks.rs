//! The reset controller's contract checks, realized (`MCU-RP2040.2`).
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
        id: "CHK-RST-MAP-POS",
        obligation: "OB-RST-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-RST-MAP-NEG",
        obligation: "OB-RST-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-RST-ALIAS-POS",
        obligation: "OB-RST-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-RST-ALIAS-NEG",
        obligation: "OB-RST-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-RST-ALIAS-READ-POS",
        obligation: "OB-RST-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-RST-ALIAS-READ-NEG",
        obligation: "OB-RST-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-RST-NARROW-WRITE-POS",
        obligation: "OB-RST-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-RST-NARROW-WRITE-NEG",
        obligation: "OB-RST-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-RST-NARROW-READ-POS",
        obligation: "OB-RST-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-RST-NARROW-READ-NEG",
        obligation: "OB-RST-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-RST-ACCESS-OTHER-POS",
        obligation: "OB-RST-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-RST-ACCESS-OTHER-NEG",
        obligation: "OB-RST-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-RST-RESERVED-POS",
        obligation: "OB-RST-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-RST-RESERVED-NEG",
        obligation: "OB-RST-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-RST-RESERVED-BITS-POS",
        obligation: "OB-RST-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-RST-RESERVED-BITS-NEG",
        obligation: "OB-RST-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-RST-READ-ONLY-POS",
        obligation: "OB-RST-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-RST-READ-ONLY-NEG",
        obligation: "OB-RST-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-RST-PARTS-POS",
        obligation: "OB-RST-PARTS",
        evidence: Evidence::Keeps(parts),
    },
    ContractCheck {
        id: "CHK-RST-PARTS-NEG",
        obligation: "OB-RST-PARTS",
        evidence: Evidence::Refuses(parts, Wrong::PartsReversed),
    },
    ContractCheck {
        id: "CHK-RST-HOLD-POS",
        obligation: "OB-RST-HOLD",
        evidence: Evidence::Keeps(hold),
    },
    ContractCheck {
        id: "CHK-RST-HOLD-NEG",
        obligation: "OB-RST-HOLD",
        evidence: Evidence::Refuses(hold, Wrong::HeldWhileClear),
    },
    ContractCheck {
        id: "CHK-RST-DONE-POS",
        obligation: "OB-RST-DONE",
        evidence: Evidence::Keeps(done),
    },
    ContractCheck {
        id: "CHK-RST-DONE-NEG",
        obligation: "OB-RST-DONE",
        evidence: Evidence::Refuses(done, Wrong::DoneMeansHeld),
    },
    ContractCheck {
        id: "CHK-RST-DONE-DELAY-POS",
        obligation: "OB-RST-DONE-DELAY",
        evidence: Evidence::Keeps(done_delay),
    },
    ContractCheck {
        id: "CHK-RST-DONE-DELAY-NEG",
        obligation: "OB-RST-DONE-DELAY",
        evidence: Evidence::Refuses(done_delay, Wrong::DoneLater),
    },
    ContractCheck {
        id: "CHK-RST-WATCHDOG-POS",
        obligation: "OB-RST-WATCHDOG",
        evidence: Evidence::Keeps(watchdog),
    },
    ContractCheck {
        id: "CHK-RST-WATCHDOG-NEG",
        obligation: "OB-RST-WATCHDOG",
        evidence: Evidence::Refuses(watchdog, Wrong::WatchdogResetsAll),
    },
    ContractCheck {
        id: "CHK-RST-WATCHDOG-HELD-POS",
        obligation: "OB-RST-WATCHDOG-HELD",
        evidence: Evidence::Keeps(watchdog_held),
    },
    ContractCheck {
        id: "CHK-RST-WATCHDOG-HELD-NEG",
        obligation: "OB-RST-WATCHDOG-HELD",
        evidence: Evidence::Refuses(watchdog_held, Wrong::WatchdogLetsGo),
    },
    ContractCheck {
        id: "CHK-RST-WATCHDOG-SELECT-POS",
        obligation: "OB-RST-WATCHDOG-SELECT",
        evidence: Evidence::Keeps(watchdog_select),
    },
    ContractCheck {
        id: "CHK-RST-WATCHDOG-SELECT-NEG",
        obligation: "OB-RST-WATCHDOG-SELECT",
        evidence: Evidence::Refuses(watchdog_select, Wrong::WatchdogForgets),
    },
    ContractCheck {
        id: "CHK-RST-RESET-POS",
        obligation: "OB-RST-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-RST-RESET-NEG",
        obligation: "OB-RST-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsFree),
    },
];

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

/// Every part, in the order of the bits of Table 202.
pub(super) const EVERY: [Part; 25] = [
    Part::Adc,
    Part::Busctrl,
    Part::Dma,
    Part::I2c0,
    Part::I2c1,
    Part::IoBank0,
    Part::IoQspi,
    Part::Jtag,
    Part::PadsBank0,
    Part::PadsQspi,
    Part::Pio0,
    Part::Pio1,
    Part::PllSys,
    Part::PllUsb,
    Part::Pwm,
    Part::Rtc,
    Part::Spi0,
    Part::Spi1,
    Part::Syscfg,
    Part::Sysinfo,
    Part::Tbman,
    Part::Timer,
    Part::Uart0,
    Part::Uart1,
    Part::Usbctrl,
];

impl Port {
    /// Hold the parts that are in reset to `wanted`, one bit for each.
    fn holds(&self, wanted: u32, why: &str) -> Result<(), String> {
        for (bit, part) in EVERY.into_iter().enumerate() {
            held(self.is_held(part) == (wanted >> bit & 1 != 0), || {
                format!(
                    "{why}: {part:?} is {}",
                    if self.is_held(part) { "held" } else { "free" }
                )
            })?;
        }
        Ok(())
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(0x0, 0x0123_4567)?;
    port.writes(0x4, 0x0055_AA33)?;
    port.reads(0x0, 0x0123_4567, "RESET")?;
    port.reads(0x4, 0x0055_AA33, "WDSEL")?;
    port.reads(0x8, 0x00DC_BA98, "RESET_DONE")
}

fn parts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for bit in 0..25 {
        port.writes(RESET, 1 << bit)?;
        port.holds(1 << bit, "one bit is set")?;
    }
    Ok(())
}

fn hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0x00BF_FFDF)?;
    port.holds(0x00BF_FFDF, "a part is held while its bit is set")?;
    port.writes(RESET, 0)?;
    port.holds(0, "all are let go")
}

fn done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RESET_DONE, 0, "all are held")?;
    port.writes(RESET, 0x01BF_FFDF)?;
    port.reads(RESET_DONE, 0x0040_0020, "two are out of reset")
}

/// The choice: at the first look.
fn done_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0)?;
    port.reads(RESET_DONE, PARTS, "at once")
}

fn watchdog(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0)?;
    port.writes(WDSEL, 0x0060_0400)?;
    port.holds(0, "the choice alone does nothing")?;
    let put_back = port.watchdog_fires();
    held(put_back == 0x0060_0400, || {
        format!("the watchdog resets {put_back:#x}")
    })
}

/// The choice: until a program lets them go.
fn watchdog_held(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RESET, 0x0000_0001)?;
    port.writes(WDSEL, 0x0060_0400)?;
    port.watchdog_fires();
    port.reads(RESET, 0x0060_0401, "held after the watchdog")?;
    port.reads(RESET_DONE, 0x019F_FBFE, "and not out of reset")
}

/// The choice: it stays.
fn watchdog_select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(WDSEL, 0x0060_0400)?;
    port.watchdog_fires();
    port.reads(WDSEL, 0x0060_0400, "after the watchdog")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RESET, PARTS, "after a power-up")?;
    port.writes(RESET, 0)?;
    port.writes(WDSEL, PARTS)?;
    port.reset();
    port.reads(RESET, PARTS, "every part is held")?;
    port.reads(WDSEL, 0, "the watchdog resets none")?;
    port.reads(RESET_DONE, 0, "none is out of reset")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2040-resets-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}
